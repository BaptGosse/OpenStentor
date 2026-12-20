//! What is missing or wrong between the computer and the console, in words a user can act on.

use openstentor_i18n::{tr, trn};
use std::fmt;
use std::path::{Path, PathBuf};

use crate::console::{Console, PlaybackChannel, UsbMode, VENDOR_ID, is_secondary_product};
use crate::graph::Graph;
use crate::tools::ToolReport;

/// A USB device seen in sysfs; the serial number is deliberately not read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UsbDevice {
    /// Where it is plugged in, as the system names it: `8-1.1`.
    pub name: String,
    pub vendor_id: u16,
    pub product_id: u16,
    pub product: Option<String>,
}

/// Default location of the USB device list.
pub fn default_usb_root() -> PathBuf {
    PathBuf::from("/sys/bus/usb/devices")
}

/// Lists USB devices from a sysfs directory (`/sys/bus/usb/devices`).
pub fn scan_usb(root: &Path) -> std::io::Result<Vec<UsbDevice>> {
    let mut devices = Vec::new();
    for entry in std::fs::read_dir(root)? {
        let path = entry?.path();
        let read = |name: &str| std::fs::read_to_string(path.join(name)).ok().map(|s| s.trim().to_owned());
        let (Some(vendor), Some(product)) = (read("idVendor"), read("idProduct")) else { continue };
        let (Ok(vendor_id), Ok(product_id)) =
            (u16::from_str_radix(&vendor, 16), u16::from_str_radix(&product, 16))
        else {
            continue;
        };
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        devices.push(UsbDevice { name, vendor_id, product_id, product: read("product") });
    }
    devices.sort_by_key(|d| (d.vendor_id, d.product_id));
    Ok(devices)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Ok,
    Info,
    Warning,
    Error,
}

/// One thing the diagnosis found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Finding {
    /// Everything needed for per-channel routing is present.
    Ready { channels: usize },
    /// A required command line tool is not installed.
    ToolMissing { binary: &'static str, package: &'static str },
    /// No answer from PipeWire.
    PipeWireUnreachable,
    /// No console on USB and none in PipeWire.
    ConsoleAbsent,
    /// The console is on USB but PipeWire has no card for it.
    ConsoleNotSeen { product_id: u16 },
    /// The card exists but its profile does not expose the console's channels.
    WrongProfile { device_id: u32, current: String, routing_index: Option<u32> },
    /// The console is in a mode with no per-channel routing.
    NotDynamic { mode: UsbMode, product_id: u16 },
    /// The mode is right but some playback channels are not listed.
    ChannelsMissing { missing: Vec<PlaybackChannel> },
}

impl Finding {
    pub fn severity(&self) -> Severity {
        match self {
            Finding::Ready { .. } => Severity::Ok,
            Finding::NotDynamic {
                mode:
                    UsbMode::Basic
                    | UsbMode::LegacyMultitrack
                    | UsbMode::LegacyCaptureMultitrack
                    | UsbMode::CaptureMultitrack
                    | UsbMode::PlaybackMultitrack,
                ..
            } => Severity::Warning,
            Finding::ChannelsMissing { .. } => Severity::Warning,
            Finding::NotDynamic { .. } => Severity::Info,
            _ => Severity::Error,
        }
    }

    pub fn title(&self) -> String {
        match self {
            Finding::Ready { channels } => {
                tr!("The console is ready: {channels} playback channels available", channels = channels)
            }
            Finding::ToolMissing { binary, .. } => {
                tr!("A part of PipeWire is missing ({binary})", binary = binary)
            }
            Finding::PipeWireUnreachable => tr!("PipeWire does not answer"),
            Finding::ConsoleAbsent => tr!("No console found"),
            Finding::ConsoleNotSeen { .. } => {
                tr!("The console is connected but PipeWire does not see it")
            }
            Finding::WrongProfile { current, .. } => {
                tr!("The console's sound card uses the \"{current}\" profile", current = current)
            }
            Finding::NotDynamic { mode, .. } => tr!("The console is in {name} mode", name = mode.name()),
            Finding::ChannelsMissing { missing } => {
                trn!("{n} console channel is missing", "{n} console channels are missing", missing.len())
            }
        }
    }

    /// What to do about it.
    pub fn fix(&self) -> Option<String> {
        Some(match self {
            Finding::Ready { .. } => return None,
            Finding::ToolMissing { package, .. } => tr!("Install {package}.", package = package),
            Finding::PipeWireUnreachable => {
                tr!(
                    "Start the PipeWire session (`systemctl --user start pipewire pipewire-pulse wireplumber`)."
                )
            }
            Finding::ConsoleAbsent => {
                tr!("Connect the console's USB 1 port to the computer and switch it on.")
            }
            Finding::ConsoleNotSeen { .. } => {
                tr!(
                    "Check that WirePlumber is running and that no other program holds the sound card, then replug the USB cable."
                )
            }
            Finding::WrongProfile { routing_index: Some(_), .. } => {
                tr!("Switch the card to the \"HiFi\" profile; OpenStentor can do it for you.")
            }
            Finding::WrongProfile { routing_index: None, .. } => {
                tr!(
                    "The card offers no \"HiFi\" profile: the ALSA UCM configuration for the console is missing; update alsa-ucm-conf."
                )
            }
            Finding::NotDynamic { mode: UsbMode::Basic, .. } => {
                tr!(
                    "On the console, open Settings > Outputs > Multitrack, set the USB output to Post-fader and USB 1 Contribution to Extended (menu names as of firmware 1.7.x). The console then reconnects in dynamic multitrack mode."
                )
            }
            Finding::NotDynamic { mode: UsbMode::LegacyMultitrack, .. } => {
                tr!(
                    "This mode ties channels to the inputs and offers no per-application playback channels. Switch to dynamic multitrack (firmware 1.7.3 or later) to route applications."
                )
            }
            Finding::NotDynamic { mode: UsbMode::CaptureMultitrack, .. } => {
                tr!(
                    "Only the console's output reaches the computer per channel: applications can only play into the stereo System and Chat channels. On the console, set the USB 1 input to the expanded (virtual devices) layout to route applications."
                )
            }
            Finding::NotDynamic { mode: UsbMode::PlaybackMultitrack, .. } => {
                tr!(
                    "Applications can play into their own channels, but the faders cannot be recorded one by one. On the console, set the USB output to Post-fader (or Pre-fader) to record them."
                )
            }
            Finding::NotDynamic { .. } => {
                tr!("Update the console firmware, then check its USB output settings.")
            }
            Finding::ChannelsMissing { .. } => {
                tr!(
                    "Check the card profile, then replug the console; if they are still missing, update alsa-ucm-conf."
                )
            }
        })
    }
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.title())?;
        if let Some(fix) = self.fix() {
            write!(f, ". {fix}")?;
        }
        Ok(())
    }
}

/// Diagnosis of the whole chain, most important finding first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnosis {
    pub findings: Vec<Finding>,
}

impl Diagnosis {
    pub fn is_ready(&self) -> bool {
        self.findings.iter().all(|f| f.severity() <= Severity::Info)
            && self.findings.iter().any(|f| matches!(f, Finding::Ready { .. }))
    }

    pub fn worst(&self) -> Severity {
        self.findings.iter().map(Finding::severity).max().unwrap_or(Severity::Ok)
    }
}

/// Diagnoses the computer side of the console.
///
/// `usb` comes from [`scan_usb`]; `tools` from [`ToolReport::probe`] when the caller has it.
pub fn diagnose(graph: &Graph, usb: &[UsbDevice], tools: Option<&ToolReport>) -> Diagnosis {
    let mut findings = Vec::new();
    if let Some(report) = tools {
        for tool in report.missing.iter().filter(|t| t.required()) {
            findings.push(Finding::ToolMissing { binary: tool.binary(), package: tool.package_hint() });
        }
        if !findings.is_empty() {
            return Diagnosis { findings };
        }
    }
    if !graph.is_connected() {
        findings.push(Finding::PipeWireUnreachable);
        return Diagnosis { findings };
    }
    let usb_console = usb.iter().find(|d| d.vendor_id == VENDOR_ID && !is_secondary_product(d.product_id));
    let Some(console) = Console::detect(graph) else {
        findings.push(match usb_console {
            Some(d) => Finding::ConsoleNotSeen { product_id: d.product_id },
            None => Finding::ConsoleAbsent,
        });
        return Diagnosis { findings };
    };
    if !console.card.profile_is_routing() {
        findings.push(Finding::WrongProfile {
            device_id: console.card.device_id,
            current: console
                .card
                .active_profile
                .as_ref()
                .map_or_else(|| "off".to_owned(), |p| p.name.clone()),
            routing_index: console.card.routing_profile().map(|p| p.index),
        });
        return Diagnosis { findings };
    }
    if console.card.mode != UsbMode::DynamicMultitrack {
        findings.push(Finding::NotDynamic { mode: console.card.mode, product_id: console.card.product_id });
        return Diagnosis { findings };
    }
    let missing = console.missing_playback();
    if missing.is_empty() {
        findings.push(Finding::Ready { channels: console.playback.len() });
    } else {
        findings.push(Finding::ChannelsMissing { missing });
    }
    Diagnosis { findings }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tools::Tool;
    use serde_json::Value;

    fn graph(text: &str) -> Graph {
        Graph::from_dump(text).unwrap()
    }

    fn usb(product_id: u16) -> Vec<UsbDevice> {
        vec![UsbDevice {
            name: "8-1.1".into(),
            vendor_id: VENDOR_ID,
            product_id,
            product: Some("RODECaster Pro II".into()),
        }]
    }

    #[test]
    fn dynamic_mode_is_ready() {
        let g = graph(include_str!("../tests/fixtures/dynamic.json"));
        let d = diagnose(&g, &usb(0x0094), None);
        assert_eq!(d.findings, [Finding::Ready { channels: 6 }]);
        assert!(d.is_ready());
        assert_eq!(d.worst(), Severity::Ok);
    }

    #[test]
    fn basic_mode_names_the_console_setting() {
        let g = graph(include_str!("../tests/fixtures/basic.json"));
        let d = diagnose(&g, &usb(0x0037), None);
        assert!(matches!(d.findings[0], Finding::NotDynamic { mode: UsbMode::Basic, .. }));
        let text = d.findings[0].to_string();
        assert!(text.contains("Post-fader") && text.contains("Extended"), "{text}");
        assert!(!d.is_ready());
    }

    #[test]
    fn wrong_profile_offers_the_routing_profile() {
        let text = include_str!("../tests/fixtures/dynamic.json");
        let mut objects: Vec<Value> = serde_json::from_str(text).unwrap();
        for o in &mut objects {
            if o["info"]["props"]["device.vendor.id"] == "0x19f7" {
                o["info"]["params"]["Profile"] =
                    serde_json::json!([{"index": 0, "name": "off", "description": "Off"}]);
            }
        }
        let g = graph(&serde_json::to_string(&objects).unwrap());
        let d = diagnose(&g, &usb(0x0094), None);
        match &d.findings[0] {
            Finding::WrongProfile { current, routing_index, .. } => {
                assert_eq!(current, "off");
                assert_eq!(*routing_index, Some(1));
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn console_on_usb_but_unseen_by_pipewire() {
        let text = include_str!("../tests/fixtures/dynamic.json");
        let mut objects: Vec<Value> = serde_json::from_str(text).unwrap();
        objects.retain(|o| {
            o["info"]["props"]["device.vendor.id"] != "0x19f7"
                && !o["info"]["props"]["node.name"].as_str().unwrap_or("").contains("RODECaster")
        });
        let g = graph(&serde_json::to_string(&objects).unwrap());
        assert!(matches!(
            diagnose(&g, &usb(0x0094), None).findings[0],
            Finding::ConsoleNotSeen { product_id: 0x0094 }
        ));
        assert_eq!(diagnose(&g, &[], None).findings, [Finding::ConsoleAbsent]);
    }

    #[test]
    fn empty_graph_means_pipewire_is_unreachable_and_missing_tools_come_first() {
        assert_eq!(diagnose(&Graph::new(), &[], None).findings, [Finding::PipeWireUnreachable]);
        let report = ToolReport { missing: vec![Tool::PwDump, Tool::PwLink], ..ToolReport::default() };
        let d = diagnose(&Graph::new(), &[], Some(&report));
        assert_eq!(d.findings.len(), 1);
        assert!(d.findings[0].to_string().contains("pw-dump"));
    }

    #[cfg(unix)]
    #[test]
    fn scans_usb_without_reading_serials() {
        let dir = tempfile::tempdir().unwrap();
        let dev = dir.path().join("8-1.1");
        std::fs::create_dir(&dev).unwrap();
        std::fs::write(dev.join("idVendor"), "19f7\n").unwrap();
        std::fs::write(dev.join("idProduct"), "0094\n").unwrap();
        std::fs::write(dev.join("product"), "RODECaster Pro II\n").unwrap();
        std::fs::write(dev.join("serial"), "SECRET\n").unwrap();
        std::fs::create_dir(dir.path().join("8-1.1:1.0")).unwrap();
        let found = scan_usb(dir.path()).unwrap();
        assert_eq!(found, usb(0x0094));
    }
}
