//! NDI audio, through GStreamer. NDI's own library is proprietary and is never bundled with
//! OpenStentor: when GStreamer and its NDI plugin (`gst-plugin-ndi` of gst-plugins-rs, which needs
//! the NDI runtime installed from ndi.video) are on the computer, a `gst-launch-1.0` child process
//! receives the capture on its standard input and publishes it as an NDI source.
//!
//! NDI® is a registered trademark of Vizrt NDI AB.

use std::ffi::OsString;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use openstentor_device::platform;
use openstentor_i18n::tr;

use super::bus::{RATE, Subscription};

pub const SINK: &str = "ndisink";
pub const COMBINER: &str = "ndisinkcombiner";
pub const DEFAULT_NAME: &str = "OpenStentor";
const NAME_LEN: usize = 64;
const LINE_LEN: usize = 160;

/// How the sound is given to the NDI sink.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// The sink takes audio on its own.
    Direct,
    /// The sink takes what `ndisinkcombiner` makes, which wants a picture: a tiny black one is sent.
    Combined,
}

/// What the computer can do about NDI.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Support {
    Ready(Mode),
    NoGstreamer,
    NoPlugin,
    NoAudio,
}

impl Support {
    /// What to tell the person when NDI cannot start, with what to install.
    pub fn problem(self) -> Option<String> {
        match self {
            Support::Ready(_) => None,
            Support::NoGstreamer => Some(tr!(
                "GStreamer is not installed. NDI needs GStreamer, its NDI plugin and the NDI runtime from ndi.video"
            )),
            Support::NoPlugin => Some(tr!(
                "The NDI plugin of GStreamer is not available. Install the NDI runtime from ndi.video and the plugin gst-plugin-ndi (from your distribution or from gst-plugins-rs), then turn NDI on again"
            )),
            Support::NoAudio => Some(tr!(
                "This NDI plugin of GStreamer cannot send sound alone. Update it to a recent gst-plugins-rs"
            )),
        }
    }
}

/// The GStreamer programs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tools {
    pub launch: PathBuf,
    pub inspect: PathBuf,
}

pub fn find_tools() -> Option<Tools> {
    Some(Tools {
        launch: platform::find_program("gst-launch-1.0")?,
        inspect: platform::find_program("gst-inspect-1.0")?,
    })
}

/// What `gst-inspect-1.0 <element>` prints, `None` when the element is not there or its library
/// (the NDI runtime) cannot be loaded.
pub fn inspect(tools: &Tools, element: &str) -> Option<String> {
    let output = platform::command(&tools.inspect)
        .arg(element)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    output.status.success().then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Decides from what `gst-inspect-1.0` says about an element. `inspect` answers for one element.
pub fn detect(has_tools: bool, inspect: &dyn Fn(&str) -> Option<String>) -> Support {
    if !has_tools {
        return Support::NoGstreamer;
    }
    let Some(sink) = inspect(SINK).filter(|text| text.contains("ndi-name")) else {
        return Support::NoPlugin;
    };
    if sink.contains("audio/x-raw") {
        Support::Ready(Mode::Direct)
    } else if inspect(COMBINER).is_some() {
        Support::Ready(Mode::Combined)
    } else {
        Support::NoAudio
    }
}

/// The name of the source as it is given to the sink: no control characters, no quotes, no
/// backslash, no `!` (the separator of a pipeline), at most 64 characters.
pub fn clean_name(text: &str) -> String {
    let kept: String = text
        .chars()
        .filter(|c| !c.is_control() && !matches!(c, '"' | '\'' | '\\' | '!'))
        .take(NAME_LEN)
        .collect();
    let kept = kept.trim();
    if kept.is_empty() { DEFAULT_NAME.to_string() } else { kept.to_string() }
}

/// The caps of the raw sound that comes in: more than two channels have no position.
pub fn caps(channels: usize) -> String {
    let mask = if channels > 2 { ",channel-mask=(bitmask)0x0" } else { "" };
    format!("audio/x-raw,format=F32LE,layout=interleaved,rate={RATE},channels={channels}{mask}")
}

/// The command line of `gst-launch-1.0`: float samples on its standard input, `channels` wide at
/// 48 kHz, published as the NDI source `name`.
pub fn launch_args(mode: Mode, name: &str, channels: usize) -> Vec<OsString> {
    let channels = channels.max(1);
    let name = clean_name(name);
    let block = channels * 4 * (RATE as usize / 100);
    let audio = [
        "fdsrc".to_string(),
        "fd=0".into(),
        "do-timestamp=true".into(),
        format!("blocksize={block}"),
        "!".into(),
        caps(channels),
        "!".into(),
        "audioconvert".into(),
        "!".into(),
        "queue".into(),
        "!".into(),
    ];
    let mut args: Vec<String> = vec!["-q".into()];
    match mode {
        Mode::Direct => {
            args.extend(audio);
            args.extend([SINK.to_string(), format!("ndi-name={name}")]);
        }
        Mode::Combined => {
            args.extend([
                COMBINER.to_string(),
                "name=combiner".into(),
                "!".into(),
                SINK.into(),
                format!("ndi-name={name}"),
            ]);
            args.extend(audio);
            args.push("combiner.audio".into());
            args.extend(
                [
                    "videotestsrc",
                    "is-live=true",
                    "pattern=black",
                    "!",
                    "video/x-raw,format=UYVY,width=64,height=36,framerate=25/1",
                    "!",
                    "queue",
                    "!",
                    "combiner.video",
                ]
                .map(String::from),
            );
        }
    }
    args.into_iter().map(OsString::from).collect()
}

/// A running `gst-launch-1.0`, fed with the sound of a subscription. It stops when dropped.
pub struct Sender {
    stop: Arc<AtomicBool>,
    child: Child,
    problem: Arc<Mutex<Option<String>>>,
}

impl Sender {
    pub fn start(launch: &Path, args: Vec<OsString>, sub: Subscription) -> Result<Sender, String> {
        let mut child = platform::command(launch)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| tr!("Cannot start {program}: {error}", program = "gst-launch-1.0", error = e))?;
        let (Some(stdin), Some(stderr)) = (child.stdin.take(), child.stderr.take()) else {
            let _ = child.kill();
            let _ = child.wait();
            return Err(tr!(
                "Cannot start {program}: {error}",
                program = "gst-launch-1.0",
                error = "no pipe"
            ));
        };
        let stop = Arc::new(AtomicBool::new(false));
        let problem = Arc::new(Mutex::new(None));
        let last = Arc::new(Mutex::new(String::new()));
        let line = last.clone();
        thread::spawn(move || {
            for text in BufReader::new(stderr).lines().map_while(Result::ok) {
                let text: String = text.chars().filter(|c| !c.is_control()).take(LINE_LEN).collect();
                if !text.trim().is_empty() {
                    *line.lock().unwrap_or_else(|e| e.into_inner()) = text;
                }
            }
        });
        let (flag, tell) = (stop.clone(), problem.clone());
        let mut stdin = stdin;
        thread::spawn(move || {
            let mut bytes = Vec::new();
            while !flag.load(Ordering::Relaxed) {
                match sub.rx.recv_timeout(Duration::from_millis(200)) {
                    Ok(chunk) => {
                        bytes.clear();
                        bytes.extend(chunk.iter().flat_map(|s| s.to_le_bytes()));
                        if stdin.write_all(&bytes).is_err() {
                            break;
                        }
                    }
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                    Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
                }
            }
            if !flag.load(Ordering::Relaxed) {
                thread::sleep(Duration::from_millis(300));
                let detail = last.lock().unwrap_or_else(|e| e.into_inner()).clone();
                *tell.lock().unwrap_or_else(|e| e.into_inner()) = Some(stopped(&detail));
            }
        });
        Ok(Sender { stop, child, problem })
    }

    /// What went wrong, once the sound or the NDI sink has stopped by itself.
    pub fn problem(&self) -> Option<String> {
        self.problem.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}

/// The text shown when GStreamer stops by itself, with the last thing it said.
pub fn stopped(detail: &str) -> String {
    let base = tr!("NDI stopped. Check that the NDI runtime from ndi.video is installed");
    if detail.trim().is_empty() { base } else { format!("{base} ({})", detail.trim()) }
}

impl Drop for Sender {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    fn text(args: &[OsString]) -> String {
        args.iter().map(|a| a.to_string_lossy().into_owned()).collect::<Vec<_>>().join(" ")
    }

    fn inspecting(known: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
        move |element| known.iter().find(|(name, _)| *name == element).map(|(_, out)| out.to_string())
    }

    const SINK_COMBINED: &str = "Factory Details:\n  Rank none\nPad Templates:\n  SINK template: 'sink'\n    Capabilities:\n      application/x-ndi\nElement Properties:\n  ndi-name            : NDI Name\n";
    const SINK_AUDIO: &str = "Pad Templates:\n  SINK template: 'sink'\n    Capabilities:\n      audio/x-raw\n      video/x-raw\nElement Properties:\n  ndi-name            : NDI Name\n";

    #[test]
    fn without_gstreamer_nothing_is_tried() {
        let never = |_: &str| -> Option<String> { panic!("nothing is run without GStreamer") };
        assert_eq!(detect(false, &never), Support::NoGstreamer);
    }

    #[test]
    fn a_missing_plugin_or_runtime_is_told_apart_from_a_working_one() {
        assert_eq!(detect(true, &inspecting(&[])), Support::NoPlugin);
        let other = inspecting(&[(SINK, "Element Properties:\n  name : name of the object\n")]);
        assert_eq!(detect(true, &other), Support::NoPlugin);
    }

    #[test]
    fn the_way_to_give_the_sound_follows_what_the_plugin_accepts() {
        let direct = inspecting(&[(SINK, SINK_AUDIO)]);
        assert_eq!(detect(true, &direct), Support::Ready(Mode::Direct));
        let combined = inspecting(&[(SINK, SINK_COMBINED), (COMBINER, "Factory Details:\n")]);
        assert_eq!(detect(true, &combined), Support::Ready(Mode::Combined));
        let alone = inspecting(&[(SINK, SINK_COMBINED)]);
        assert_eq!(detect(true, &alone), Support::NoAudio);
    }

    #[test]
    fn what_to_install_is_said_in_words() {
        assert!(Support::Ready(Mode::Direct).problem().is_none());
        let gstreamer = Support::NoGstreamer.problem().expect("text");
        assert!(gstreamer.contains("GStreamer") && gstreamer.contains("ndi.video"));
        let plugin = Support::NoPlugin.problem().expect("text");
        assert!(
            plugin.contains("ndi.video")
                && plugin.contains("gst-plugin-ndi")
                && plugin.contains("gst-plugins-rs")
        );
        assert!(Support::NoAudio.problem().expect("text").contains("sound alone"));
    }

    #[test]
    fn the_command_line_reads_floats_on_the_standard_input() {
        let line = text(&launch_args(Mode::Direct, "Studio", 2));
        assert_eq!(
            line,
            "-q fdsrc fd=0 do-timestamp=true blocksize=3840 ! audio/x-raw,format=F32LE,layout=interleaved,rate=48000,channels=2 ! audioconvert ! queue ! ndisink ndi-name=Studio"
        );
    }

    #[test]
    fn many_channels_are_unpositioned_and_the_block_follows_the_width() {
        let line = text(&launch_args(Mode::Direct, "Studio", 8));
        assert!(line.contains("channels=8,channel-mask=(bitmask)0x0"), "{line}");
        assert!(line.contains("blocksize=15360"), "{line}");
        assert!(!caps(2).contains("channel-mask") && !caps(1).contains("channel-mask"));
        assert!(text(&launch_args(Mode::Direct, "Studio", 0)).contains("channels=1"));
    }

    #[test]
    fn the_combined_way_adds_a_tiny_black_picture() {
        let line = text(&launch_args(Mode::Combined, "OpenStentor", 2));
        assert!(
            line.starts_with("-q ndisinkcombiner name=combiner ! ndisink ndi-name=OpenStentor fdsrc"),
            "{line}"
        );
        assert!(line.contains("! queue ! combiner.audio videotestsrc is-live=true pattern=black"), "{line}");
        assert!(line.ends_with("! queue ! combiner.video"), "{line}");
    }

    #[test]
    fn the_name_of_the_source_cannot_break_the_command_line() {
        assert_eq!(clean_name("  Studio (main) "), "Studio (main)");
        assert_eq!(clean_name("a\"b'c\\d\ne!"), "abcde");
        assert_eq!(clean_name(""), "OpenStentor");
        assert_eq!(clean_name("\"\""), "OpenStentor");
        assert_eq!(clean_name(&"x".repeat(100)).len(), 64);
        let args = launch_args(Mode::Direct, "a\" ! filesrc location=/etc/passwd", 2);
        assert!(!text(&args).contains('"') && !text(&args).contains("a !"));
        assert_eq!(args.iter().filter(|a| a.to_string_lossy().starts_with("ndi-name=")).count(), 1);
    }

    #[cfg(unix)]
    #[test]
    fn turning_ndi_off_does_not_wait_for_a_program_that_stopped_reading() {
        use crate::lan::bus::tests::Fake;
        use crate::lan::bus::{Bus, ChannelSet};
        use std::sync::atomic::AtomicUsize;
        let bus = Bus::new(ChannelSet::main(), Arc::new(Fake { opened: AtomicUsize::new(0) }));
        let sub = bus.subscribe().expect("subscription");
        let sender = Sender::start(Path::new("/bin/sleep"), vec!["30".into()], sub).expect("started");
        thread::sleep(Duration::from_millis(1500));
        let start = Instant::now();
        drop(sender);
        assert!(start.elapsed() < Duration::from_secs(2), "{:?}", start.elapsed());
    }

    #[test]
    fn a_stop_by_itself_says_what_gstreamer_said_last() {
        assert!(stopped("").ends_with("is installed"));
        assert!(stopped("  ERROR: no NDI ").ends_with("(ERROR: no NDI)"));
    }
}
