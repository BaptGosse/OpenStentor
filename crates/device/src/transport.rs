//! Report channels to a console and the errors they raise.
//!
//! [`Transport`] is all the session needs. Each operating system provides its own: `hidraw` on
//! Linux, the `hidapi` crate on Windows and macOS, and a scriptable simulation for tests.

use std::fmt;
use std::io;
use std::time::Duration;

#[cfg(target_os = "linux")]
pub mod hidraw;

#[cfg(any(target_os = "windows", target_os = "macos"))]
pub mod hid;

pub mod scripted;

/// A bidirectional HID report channel to a console (real or simulated).
pub trait Transport: Send {
    fn write_report(&mut self, report: &[u8]) -> io::Result<()>;

    /// Waits up to `timeout` for one input report. `Ok(None)` means nothing arrived in time.
    /// An error means the channel is gone for good.
    fn read_report(&mut self, timeout: Duration) -> io::Result<Option<Vec<u8>>>;
}

impl<T: Transport + ?Sized> Transport for Box<T> {
    fn write_report(&mut self, report: &[u8]) -> io::Result<()> {
        (**self).write_report(report)
    }

    fn read_report(&mut self, timeout: Duration) -> io::Result<Option<Vec<u8>>> {
        (**self).read_report(timeout)
    }
}

/// Why a console could not be opened.
#[derive(Debug)]
pub enum OpenError {
    /// The system refuses access: on Linux, the udev rule is missing.
    NoAccess,
    /// Another program holds the console exclusively.
    Busy,
    /// The console vanished between the scan and the open.
    Gone,
    Other(io::Error),
}

impl OpenError {
    /// Sorts an operating system error into one of the cases above.
    pub fn classify(e: io::Error) -> OpenError {
        match e.kind() {
            io::ErrorKind::PermissionDenied => return OpenError::NoAccess,
            io::ErrorKind::ResourceBusy => return OpenError::Busy,
            io::ErrorKind::NotFound => return OpenError::Gone,
            _ => {}
        }
        match e.raw_os_error() {
            Some(code) if BUSY_CODES.contains(&code) => OpenError::Busy,
            Some(code) if GONE_CODES.contains(&code) => OpenError::Gone,
            _ => OpenError::Other(e),
        }
    }
}

impl fmt::Display for OpenError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            OpenError::NoAccess => f.write_str("the system does not let this user open the console"),
            OpenError::Busy => f.write_str("another program is using the console"),
            OpenError::Gone => f.write_str("the console is no longer there"),
            OpenError::Other(e) => write!(f, "cannot open the console: {e}"),
        }
    }
}

impl std::error::Error for OpenError {}

#[cfg(unix)]
const BUSY_CODES: [i32; 1] = [16];
#[cfg(windows)]
const BUSY_CODES: [i32; 2] = [32, 33];
#[cfg(not(any(unix, windows)))]
const BUSY_CODES: [i32; 0] = [];

/// Error codes meaning that the device is gone (no such file, I/O error, no such device,
/// protocol error, shut down).
#[cfg(target_os = "linux")]
const GONE_CODES: [i32; 6] = [2, 5, 6, 19, 71, 108];
#[cfg(target_os = "macos")]
const GONE_CODES: [i32; 6] = [2, 5, 6, 19, 58, 100];
#[cfg(windows)]
const GONE_CODES: [i32; 3] = [2, 31, 433];
#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
const GONE_CODES: [i32; 0] = [];

/// True when a read or write failed because the console was unplugged or restarted.
pub fn is_disconnect(e: &io::Error) -> bool {
    matches!(e.kind(), io::ErrorKind::BrokenPipe | io::ErrorKind::UnexpectedEof | io::ErrorKind::NotFound)
        || e.raw_os_error().is_some_and(|c| GONE_CODES.contains(&c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_errors_are_sorted() {
        let denied = io::Error::from(io::ErrorKind::PermissionDenied);
        assert!(matches!(OpenError::classify(denied), OpenError::NoAccess));
        let busy = io::Error::from(io::ErrorKind::ResourceBusy);
        assert!(matches!(OpenError::classify(busy), OpenError::Busy));
        let missing = io::Error::from(io::ErrorKind::NotFound);
        assert!(matches!(OpenError::classify(missing), OpenError::Gone));
        let other = io::Error::other("strange");
        assert!(matches!(OpenError::classify(other), OpenError::Other(_)));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn raw_codes_are_understood() {
        assert!(matches!(OpenError::classify(io::Error::from_raw_os_error(16)), OpenError::Busy));
        assert!(matches!(OpenError::classify(io::Error::from_raw_os_error(19)), OpenError::Gone));
        assert!(is_disconnect(&io::Error::from_raw_os_error(19)));
        assert!(is_disconnect(&io::Error::from_raw_os_error(5)));
        assert!(!is_disconnect(&io::Error::from_raw_os_error(1)));
    }

    #[test]
    fn disconnects_are_recognised() {
        assert!(is_disconnect(&io::Error::from(io::ErrorKind::BrokenPipe)));
        assert!(!is_disconnect(&io::Error::other("x")));
    }
}
