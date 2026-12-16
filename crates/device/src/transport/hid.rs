//! Windows and macOS: consoles found and opened through the `hidapi` crate.
//!
//! Not exercised by the automated tests, which run on Linux.

use std::ffi::CString;
use std::io;
use std::path::PathBuf;
use std::time::Duration;

use hidapi::{HidApi, HidDevice, HidError};
use opencaster_protocol::usb::REPORT_SIZE;

use crate::discovery::{Bus, Candidate, Console, Interface, VENDOR_ID, Wake, WatchGuard, poll_watch};
use crate::safety::Protection;
use crate::transport::{OpenError, Transport};

/// Consoles of the running system.
#[derive(Clone, Copy, Debug, Default)]
pub struct HidapiBus;

fn scan_all() -> Vec<Console> {
    let Ok(api) = HidApi::new() else { return Vec::new() };
    let mut found: Vec<Console> = api
        .device_list()
        .filter(|d| d.vendor_id() == VENDOR_ID)
        .filter_map(|d| {
            let node = PathBuf::from(d.path().to_string_lossy().into_owned());
            let port = format!("usb interface {}", d.interface_number());
            Console::from_candidate(&Candidate {
                product_id: d.product_id(),
                product: d.product_string().unwrap_or_default(),
                port: &port,
                bcd_device: Some(d.release_number()),
                serial: d.serial_number(),
                node: &node,
                interface: Interface::UsagePage(d.usage_page()),
            })
        })
        .collect();
    found.sort_by(|a, b| a.node.cmp(&b.node));
    found
}

fn classify(e: &HidError) -> OpenError {
    let text = e.to_string().to_lowercase();
    if text.contains("denied") {
        OpenError::NoAccess
    } else if text.contains("busy") || text.contains("sharing") || text.contains("in use") {
        OpenError::Busy
    } else if text.contains("not found") || text.contains("no such") {
        OpenError::Gone
    } else {
        OpenError::Other(io::Error::other("the system could not open the console"))
    }
}

impl Bus for HidapiBus {
    fn scan(&self) -> Vec<Console> {
        scan_all()
    }

    fn open(&self, console: &Console) -> Result<Box<dyn Transport>, OpenError> {
        let api = HidApi::new().map_err(|e| classify(&e))?;
        let path = CString::new(console.node.to_string_lossy().as_bytes()).map_err(|_| OpenError::Gone)?;
        let device = api.open_path(&path).map_err(|e| classify(&e))?;
        Ok(Box::new(Hid { device }))
    }

    fn watch(&self, wake: Wake) -> WatchGuard {
        poll_watch(Duration::from_secs(1), scan_all, wake)
    }

    fn protection(&self, _: &Console) -> Protection {
        Protection::SystemDrains
    }
}

struct Hid {
    device: HidDevice,
}

fn broken(e: &HidError) -> io::Error {
    io::Error::new(io::ErrorKind::BrokenPipe, e.to_string())
}

impl Transport for Hid {
    fn write_report(&mut self, report: &[u8]) -> io::Result<()> {
        self.device.write(report).map(|_| ()).map_err(|e| broken(&e))
    }

    fn read_report(&mut self, timeout: Duration) -> io::Result<Option<Vec<u8>>> {
        let mut buffer = [0u8; REPORT_SIZE];
        let ms = i32::try_from(timeout.as_millis()).unwrap_or(i32::MAX);
        match self.device.read_timeout(&mut buffer, ms) {
            Ok(0) => Ok(None),
            Ok(n) => Ok(Some(buffer[..n].to_vec())),
            Err(e) => Err(broken(&e)),
        }
    }
}
