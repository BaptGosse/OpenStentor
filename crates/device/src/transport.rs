use std::io;
use std::time::Duration;

/// A bidirectional HID report channel to a console (real or simulated).
pub trait Transport: Send {
    fn write_report(&mut self, report: &[u8]) -> io::Result<()>;

    /// Waits up to `timeout` for one input report. `Ok(None)` means nothing arrived in time.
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

#[cfg(target_os = "linux")]
pub mod hidraw {
    use std::fs::{self, File, OpenOptions};
    use std::io::{self, Read, Write};
    use std::path::{Path, PathBuf};
    use std::sync::mpsc::{self, RecvTimeoutError};
    use std::thread;
    use std::time::Duration;

    use opencaster_protocol::usb::REPORT_SIZE;

    const HID_ID_PREFIX: &str = "HID_ID=0003:000019F7:";

    /// First `/dev/hidrawN` node exposed by a RØDE device.
    pub fn find() -> Option<PathBuf> {
        let mut found: Vec<PathBuf> = fs::read_dir("/sys/class/hidraw")
            .ok()?
            .flatten()
            .filter(|e| {
                fs::read_to_string(e.path().join("device/uevent"))
                    .is_ok_and(|u| u.lines().any(|l| l.starts_with(HID_ID_PREFIX)))
            })
            .map(|e| PathBuf::from("/dev").join(e.file_name()))
            .collect();
        found.sort();
        found.into_iter().next()
    }

    /// Firmware version from the USB `bcdDevice` field (for example `1.7.7`).
    pub fn firmware_version() -> Option<String> {
        for e in fs::read_dir("/sys/bus/usb/devices").ok()?.flatten() {
            let p = e.path();
            if fs::read_to_string(p.join("idVendor")).is_ok_and(|v| v.trim() == "19f7")
                && let Ok(v) = fs::read_to_string(p.join("bcdDevice"))
            {
                let digits: Vec<u32> = v.trim().chars().filter_map(|c| c.to_digit(16)).collect();
                if let [a, b, c, d] = digits[..] {
                    return Some(format!("{}.{}.{}", a * 10 + b, c, d));
                }
            }
        }
        None
    }

    pub struct Hidraw {
        file: File,
        rx: mpsc::Receiver<io::Result<Vec<u8>>>,
    }

    impl Hidraw {
        pub fn open(path: &Path) -> io::Result<Self> {
            let file = OpenOptions::new().read(true).write(true).open(path)?;
            let mut reader = file.try_clone()?;
            let (tx, rx) = mpsc::channel();
            thread::spawn(move || {
                let mut buf = [0u8; REPORT_SIZE];
                loop {
                    match reader.read(&mut buf) {
                        Ok(0) => break,
                        Ok(n) => {
                            if tx.send(Ok(buf[..n].to_vec())).is_err() {
                                break;
                            }
                        }
                        Err(e) => {
                            let _ = tx.send(Err(e));
                            break;
                        }
                    }
                }
            });
            Ok(Hidraw { file, rx })
        }
    }

    impl super::Transport for Hidraw {
        fn write_report(&mut self, report: &[u8]) -> io::Result<()> {
            (&self.file).write_all(report)
        }

        fn read_report(&mut self, timeout: Duration) -> io::Result<Option<Vec<u8>>> {
            match self.rx.recv_timeout(timeout) {
                Ok(r) => r.map(Some),
                Err(RecvTimeoutError::Timeout) => Ok(None),
                Err(RecvTimeoutError::Disconnected) => {
                    Err(io::Error::new(io::ErrorKind::BrokenPipe, "console disconnected"))
                }
            }
        }
    }
}
