//! Errors of the crate, worded to tell the user what to do.

use openstentor_i18n::tr;
use std::fmt;
use std::io;
use std::path::PathBuf;

use crate::tools::{Tool, Version};

/// Failure while talking to PipeWire through its command line tools.
#[derive(Debug)]
pub enum Error {
    /// A required tool is not installed.
    MissingTool { tool: Tool },
    /// A tool is installed but older than what this crate relies on.
    ToolTooOld { tool: Tool, found: Version, required: Version },
    /// A tool could not be started.
    Spawn { tool: Tool, source: io::Error },
    /// A tool ran for too long and was stopped.
    Timeout { tool: Tool },
    /// A tool exited with an error.
    CommandFailed { tool: Tool, status: Option<i32>, stderr: String },
    /// `pw-dump` printed something that is not the expected JSON.
    Parse(String),
    /// The requested object is not in the graph.
    NotFound(String),
    /// The action makes no sense for this object.
    Invalid(String),
    /// The console has no channel for this role in its current mode.
    ChannelUnavailable { channel: String, hint: String },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::MissingTool { tool } => f.write_str(&tr!("`{binary}` was not found. Install the package that provides it: {package_hint}.", binary = tool.binary(), package_hint = tool.package_hint())),
            Error::ToolTooOld { tool, found, required } => f.write_str(&tr!("`{binary}` reports PipeWire {found}; OpenStentor needs {required} or newer. Update PipeWire ({package_hint}).", binary = tool.binary(), found = found, required = required, package_hint = tool.package_hint())),
            Error::Spawn { tool, source } => f.write_str(&tr!("`{binary}` could not be started: {source}", binary = tool.binary(), source = source)),
            Error::Timeout { tool } => {
                f.write_str(&tr!("`{binary}` did not answer in time. Is PipeWire running?", binary = tool.binary()))
            }
            Error::CommandFailed { tool, status, stderr } => {
                let status =
                    status.map_or_else(|| tr!("was interrupted"), |s| tr!("exited with {status}", status = s));
                write!(f, "`{}` {status}: {}", tool.binary(), stderr.trim())
            }
            Error::Parse(what) => f.write_str(&tr!("unexpected PipeWire output: {what}", what = what)),
            Error::NotFound(what) => f.write_str(&tr!("{what} is no longer in the audio graph", what = what)),
            Error::Invalid(what) => f.write_str(what),
            Error::ChannelUnavailable { channel, hint } => {
                f.write_str(&tr!("the console has no \"{channel}\" channel right now. {hint}", channel = channel, hint = hint))
            }
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Spawn { source, .. } => Some(source),
            _ => None,
        }
    }
}

/// Failure while reading or writing a file of ours.
#[derive(Debug)]
pub enum FileError {
    Io {
        path: PathBuf,
        source: io::Error,
    },
    Json {
        path: PathBuf,
        source: serde_json::Error,
    },
    /// The file was written by a newer version of OpenStentor.
    UnsupportedVersion {
        path: PathBuf,
        found: u32,
    },
    /// A file with the name of one of ours exists but is not ours; it is left alone.
    NotOurFile {
        path: PathBuf,
    },
    /// The file name is not one OpenStentor may touch.
    ForbiddenName {
        path: PathBuf,
    },
}

impl fmt::Display for FileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FileError::Io { path, source } => write!(f, "{}: {source}", path.display()),
            FileError::Json { path, source } => {
                f.write_str(&tr!("{file} is not valid ({source}). Fix or move the file.", file = path.display(), source = source))
            }
            FileError::UnsupportedVersion { path, found } => f.write_str(&tr!("{file} uses format version {found}, which this OpenStentor does not know. Update OpenStentor.", file = path.display(), found = found)),
            FileError::NotOurFile { path } => f.write_str(&tr!("{file} exists but was not written by OpenStentor; it was left untouched. Rename or remove it first.", file = path.display())),
            FileError::ForbiddenName { path } => {
                f.write_str(&tr!("{file} is not an OpenStentor configuration file.", file = path.display()))
            }
        }
    }
}

impl std::error::Error for FileError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            FileError::Io { source, .. } => Some(source),
            FileError::Json { source, .. } => Some(source),
            _ => None,
        }
    }
}
