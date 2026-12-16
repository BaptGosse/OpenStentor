//! Locating and running the PipeWire command line tools.

use std::collections::BTreeMap;
use std::fmt;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::error::Error;
use crate::system;

/// A tool OpenStentor talks to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Tool {
    PwDump,
    PwMetadata,
    Wpctl,
    PwCli,
    PwLink,
}

impl Tool {
    pub const ALL: [Tool; 5] = [Tool::PwDump, Tool::PwMetadata, Tool::Wpctl, Tool::PwCli, Tool::PwLink];

    /// Executable name.
    pub fn binary(self) -> &'static str {
        match self {
            Tool::PwDump => "pw-dump",
            Tool::PwMetadata => "pw-metadata",
            Tool::Wpctl => "wpctl",
            Tool::PwCli => "pw-cli",
            Tool::PwLink => "pw-link",
        }
    }

    /// Whether the integration cannot work without it.
    pub fn required(self) -> bool {
        matches!(self, Tool::PwDump | Tool::PwMetadata | Tool::Wpctl)
    }

    /// Package that provides the tool, per distribution family.
    pub fn package_hint(self) -> &'static str {
        match self {
            Tool::Wpctl => "wireplumber on Fedora, Debian, Ubuntu and Arch",
            _ => "pipewire-utils on Fedora, pipewire-bin on Debian and Ubuntu, pipewire on Arch",
        }
    }

    fn reports_version(self) -> bool {
        !matches!(self, Tool::Wpctl)
    }
}

/// A dotted version number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Version {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

impl Version {
    pub const fn new(major: u32, minor: u32, patch: u32) -> Version {
        Version { major, minor, patch }
    }

    /// Parses `1.6.12`, ignoring any suffix such as `-rc1`.
    pub fn parse(text: &str) -> Option<Version> {
        let mut parts = text.trim().split('.').map(|p| {
            let digits: String = p.chars().take_while(char::is_ascii_digit).collect();
            digits.parse::<u32>().ok()
        });
        Some(Version::new(parts.next()??, parts.next()??, parts.next().flatten().unwrap_or(0)))
    }

    /// Reads the version out of the `--version` text of the PipeWire tools.
    pub fn from_tool_output(output: &str) -> Option<Version> {
        let line = output.lines().find(|l| l.contains("libpipewire"))?;
        line.split_whitespace().rev().find_map(Version::parse)
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// Oldest PipeWire whose `pw-dump --monitor` and `target.object` metadata this crate relies on.
pub const MIN_PIPEWIRE: Version = Version::new(0, 3, 65);

/// Result of running a command.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CommandOutput {
    pub status: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

impl CommandOutput {
    pub fn success(&self) -> bool {
        self.status == Some(0)
    }
}

/// Runs external programs; replaced by a recording double in tests.
pub trait Runner: Send + Sync {
    fn run(&self, program: &Path, args: &[String]) -> std::io::Result<CommandOutput>;
}

/// Runs programs on the system, with a time limit.
#[derive(Clone, Copy, Debug)]
pub struct SystemRunner {
    pub timeout: Duration,
}

impl Default for SystemRunner {
    fn default() -> Self {
        SystemRunner { timeout: Duration::from_secs(8) }
    }
}

fn drain<R: Read + Send + 'static>(mut pipe: R) -> std::thread::JoinHandle<String> {
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = pipe.read_to_end(&mut bytes);
        String::from_utf8_lossy(&bytes).into_owned()
    })
}

impl Runner for SystemRunner {
    fn run(&self, program: &Path, args: &[String]) -> std::io::Result<CommandOutput> {
        let mut child = Command::new(program)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        let out = child.stdout.take().map(drain);
        let err = child.stderr.take().map(drain);
        let started = Instant::now();
        let status = loop {
            if let Some(status) = child.try_wait()? {
                break status;
            }
            if started.elapsed() > self.timeout {
                let _ = child.kill();
                let _ = child.wait();
                return Err(std::io::Error::new(std::io::ErrorKind::TimedOut, "command timed out"));
            }
            std::thread::sleep(Duration::from_millis(5));
        };
        let stdout = out.map(|h| h.join().unwrap_or_default()).unwrap_or_default();
        let stderr = err.map(|h| h.join().unwrap_or_default()).unwrap_or_default();
        Ok(CommandOutput { status: status.code(), stdout, stderr })
    }
}

/// Runner that records its calls and answers from a script; for callers' tests.
#[derive(Default)]
pub struct RecordingRunner {
    calls: Mutex<Vec<(PathBuf, Vec<String>)>>,
    replies: Mutex<Vec<CommandOutput>>,
}

impl RecordingRunner {
    pub fn new() -> RecordingRunner {
        RecordingRunner::default()
    }

    /// Queues the answer of the next call; calls beyond the queue succeed with no output.
    pub fn reply(&self, output: CommandOutput) {
        if let Ok(mut replies) = self.replies.lock() {
            replies.push(output);
        }
    }

    /// Calls so far, as `program args...` lines using the program's file name.
    pub fn lines(&self) -> Vec<String> {
        let calls = self.calls.lock().map(|c| c.clone()).unwrap_or_default();
        calls
            .into_iter()
            .map(|(program, args)| {
                let name = program.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                std::iter::once(name).chain(args).collect::<Vec<_>>().join(" ")
            })
            .collect()
    }
}

impl Runner for RecordingRunner {
    fn run(&self, program: &Path, args: &[String]) -> std::io::Result<CommandOutput> {
        if let Ok(mut calls) = self.calls.lock() {
            calls.push((program.to_path_buf(), args.to_vec()));
        }
        let reply = self.replies.lock().ok().and_then(|mut r| (!r.is_empty()).then(|| r.remove(0)));
        Ok(reply.unwrap_or(CommandOutput { status: Some(0), ..CommandOutput::default() }))
    }
}

/// Where a tool was found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolInfo {
    pub tool: Tool,
    pub path: PathBuf,
    /// PipeWire version the tool reports; `None` for `wpctl`, which has no version option.
    pub version: Option<Version>,
}

/// Everything found, and everything missing, in one pass.
#[derive(Clone, Debug, Default)]
pub struct ToolReport {
    pub found: Vec<ToolInfo>,
    pub missing: Vec<Tool>,
    pub too_old: Vec<(Tool, Version)>,
}

impl ToolReport {
    /// Searches `dirs` for each tool and asks the PipeWire tools for their version.
    pub fn probe(runner: &dyn Runner, dirs: &[PathBuf]) -> ToolReport {
        let mut report = ToolReport::default();
        for tool in Tool::ALL {
            let Some(path) = find_executable(tool.binary(), dirs) else {
                report.missing.push(tool);
                continue;
            };
            let version = if tool.reports_version() {
                runner
                    .run(&path, &["--version".to_owned()])
                    .ok()
                    .and_then(|o| Version::from_tool_output(&format!("{}{}", o.stdout, o.stderr)))
            } else {
                None
            };
            if let Some(v) = version
                && v < MIN_PIPEWIRE
            {
                report.too_old.push((tool, v));
            }
            report.found.push(ToolInfo { tool, path, version });
        }
        report
    }

    /// Fails with the first problem among the required tools.
    pub fn require(self) -> Result<Tools, Error> {
        if let Some(&tool) = self.missing.iter().find(|t| t.required()) {
            return Err(Error::MissingTool { tool });
        }
        if let Some(&(tool, found)) = self.too_old.iter().find(|(t, _)| t.required()) {
            return Err(Error::ToolTooOld { tool, found, required: MIN_PIPEWIRE });
        }
        Ok(Tools { infos: self.found.into_iter().map(|i| (i.tool, i)).collect() })
    }
}

/// Located tools, ready to run.
#[derive(Clone, Debug)]
pub struct Tools {
    infos: BTreeMap<Tool, ToolInfo>,
}

impl Tools {
    /// Locates the tools on `PATH`.
    pub fn locate() -> Result<Tools, Error> {
        ToolReport::probe(&SystemRunner::default(), &path_dirs()).require()
    }

    pub fn info(&self, tool: Tool) -> Option<&ToolInfo> {
        self.infos.get(&tool)
    }

    /// Path of `tool`, or the typed error naming its package.
    pub fn path(&self, tool: Tool) -> Result<&Path, Error> {
        self.infos.get(&tool).map(|i| i.path.as_path()).ok_or(Error::MissingTool { tool })
    }

    /// Highest PipeWire version reported by the tools.
    pub fn pipewire_version(&self) -> Option<Version> {
        self.infos.values().filter_map(|i| i.version).max()
    }

    /// Runs `tool` and returns its output, failing on a non-zero exit.
    pub fn run(&self, runner: &dyn Runner, tool: Tool, args: &[&str]) -> Result<CommandOutput, Error> {
        let path = self.path(tool)?;
        let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
        let output = runner.run(path, &args).map_err(|source| {
            if source.kind() == std::io::ErrorKind::TimedOut {
                Error::Timeout { tool }
            } else {
                Error::Spawn { tool, source }
            }
        })?;
        if output.success() {
            Ok(output)
        } else {
            Err(Error::CommandFailed { tool, status: output.status, stderr: output.stderr })
        }
    }

    /// Doubles with fake paths for tests.
    pub fn for_tests() -> Tools {
        let infos = Tool::ALL
            .into_iter()
            .map(|tool| {
                let info = ToolInfo {
                    tool,
                    path: PathBuf::from(tool.binary()),
                    version: Some(Version::new(1, 6, 12)),
                };
                (tool, info)
            })
            .collect();
        Tools { infos }
    }
}

/// Directories of `PATH`.
pub fn path_dirs() -> Vec<PathBuf> {
    std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect()).unwrap_or_default()
}

fn find_executable(name: &str, dirs: &[PathBuf]) -> Option<PathBuf> {
    dirs.iter().map(|d| d.join(name)).find(|p| system::is_executable(p))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_executable(_path: &Path) {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(_path, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
    }

    #[test]
    fn parses_versions() {
        assert_eq!(Version::parse("1.6.12"), Some(Version::new(1, 6, 12)));
        assert_eq!(Version::parse("0.3.65-rc1"), Some(Version::new(0, 3, 65)));
        assert_eq!(Version::parse("1.2"), Some(Version::new(1, 2, 0)));
        assert_eq!(Version::parse("abc"), None);
        let out = "pw-dump\nCompiled with libpipewire 1.6.12\nLinked with libpipewire 1.4.2\n";
        assert_eq!(Version::from_tool_output(out), Some(Version::new(1, 6, 12)));
        assert_eq!(Version::from_tool_output("nothing"), None);
    }

    #[test]
    fn missing_tool_names_its_package() {
        let report = ToolReport::probe(&RecordingRunner::new(), &[]);
        let err = report.require().unwrap_err();
        assert!(matches!(err, Error::MissingTool { tool: Tool::PwDump }));
        assert!(err.to_string().contains("pipewire-utils"));
        assert!(Error::MissingTool { tool: Tool::Wpctl }.to_string().contains("wireplumber"));
    }

    #[test]
    fn finds_executables_and_checks_versions() {
        let dir = tempfile::tempdir().unwrap();
        for tool in Tool::ALL {
            let path = dir.path().join(tool.binary());
            std::fs::write(&path, "#!/bin/sh\n").unwrap();
            make_executable(&path);
        }
        let plain = dir.path().join("not-a-tool");
        std::fs::write(plain, "").unwrap();
        let runner = RecordingRunner::new();
        for _ in 0..4 {
            runner.reply(CommandOutput {
                status: Some(0),
                stdout: "x\nCompiled with libpipewire 1.6.12\n".into(),
                stderr: String::new(),
            });
        }
        let report = ToolReport::probe(&runner, &[dir.path().to_path_buf()]);
        assert!(report.missing.is_empty());
        let tools = report.require().unwrap();
        assert_eq!(tools.pipewire_version(), Some(Version::new(1, 6, 12)));
        assert!(tools.info(Tool::Wpctl).unwrap().version.is_none());
    }

    #[test]
    fn old_pipewire_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("pw-dump");
        std::fs::write(&path, "").unwrap();
        make_executable(&path);
        let runner = RecordingRunner::new();
        runner.reply(CommandOutput {
            status: Some(0),
            stdout: "Compiled with libpipewire 0.3.40".into(),
            stderr: String::new(),
        });
        let report = ToolReport::probe(&runner, &[dir.path().to_path_buf()]);
        assert_eq!(report.too_old.len(), 1);
    }

    #[cfg(unix)]
    #[test]
    fn system_runner_captures_output_and_times_out() {
        let runner = SystemRunner { timeout: Duration::from_millis(200) };
        let out = runner.run(Path::new("/bin/sh"), &["-c".into(), "echo hi; echo err >&2".into()]).unwrap();
        assert_eq!(out.stdout.trim(), "hi");
        assert_eq!(out.stderr.trim(), "err");
        assert!(out.success());
        let err = runner.run(Path::new("/bin/sh"), &["-c".into(), "sleep 5".into()]).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::TimedOut);
    }

    #[test]
    fn failing_command_is_a_typed_error() {
        let tools = Tools::for_tests();
        let runner = RecordingRunner::new();
        runner.reply(CommandOutput { status: Some(1), stdout: String::new(), stderr: "boom\n".into() });
        let err = tools.run(&runner, Tool::Wpctl, &["status"]).unwrap_err();
        assert!(matches!(err, Error::CommandFailed { tool: Tool::Wpctl, status: Some(1), .. }));
        assert!(err.to_string().contains("boom"));
    }
}
