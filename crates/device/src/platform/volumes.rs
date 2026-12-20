//! The console's volumes on Windows and macOS: recognising them among the disks of the
//! computer, waiting for them and letting them go.
//!
//! - The pad storage is a USB disk called `Linux File-Stor Gadget` with a FAT32 filesystem and a
//!   `pads` folder.
//! - The SD card shows through a separate USB card reader (`05e3:0764`) as an exFAT volume
//!   labelled `RodeCaster` with a `RODECaster` folder.
//!
//! A disk that does not match is never mounted, read nor released, and neither is one that cannot be
//! proven to belong to the console that was asked for it: see [`crate::place`].

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::Value as Json;

use crate::place::{Doubt, Owner, Place, Thing};
use crate::platform;
use crate::sdcard::{CARD_LABEL, READER_PRODUCT_ID, READER_VENDOR_ID, looks_like_card};
use crate::transfer::{
    Error, GADGET_MODEL, Hesitation, Storage, Volume, VolumeKind, in_use, looks_like_pad_storage,
};

const POLL: Duration = Duration::from_millis(500);
const MOUNT_GRACE: Duration = Duration::from_secs(4);
const RELEASE_ATTEMPTS: u32 = 5;
/// Times a card that was mounted for writing is mounted again read-only before it is read as it is.
const REOPEN_ATTEMPTS: u32 = 3;
const RETRY: Duration = Duration::from_secs(1);
/// Times the system may fail to describe its disks while one of them is appearing.
const LOOK_ATTEMPTS: u32 = 4;
/// Nothing may be mounted for this long before the storage counts as released: when the console has
/// just lent it, the system may still be about to mount it.
const SETTLE: Duration = Duration::from_secs(1);

const READER: (u16, u16) = (READER_VENDOR_ID, READER_PRODUCT_ID);

/// A filesystem of an external USB disk.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Found {
    /// What the system calls it: `E:` or `disk4s1`.
    pub device: String,
    /// Model of the disk that holds it.
    pub model: String,
    pub label: String,
    /// Lower case name of the filesystem.
    pub filesystem: String,
    /// USB identity of the disk, when the system tells it.
    pub usb: Option<(u16, u16)>,
    /// Where the disk is plugged in, when the system tells it.
    pub place: Option<Place>,
    pub mount: Option<PathBuf>,
    /// Mounted for writing, on a system that can mount it read-only instead.
    pub writable: bool,
}

impl Found {
    /// Whether this is a console's volume of that kind. Which console it belongs to is for [`Owner`]
    /// to say.
    pub fn is(&self, kind: VolumeKind) -> bool {
        match kind {
            VolumeKind::PadStorage => {
                self.model.contains(GADGET_MODEL)
                    && (self.filesystem.contains("fat") || self.filesystem.contains("msdos"))
                    && !self.filesystem.contains("exfat")
            }
            VolumeKind::SdCard => {
                let labelled = self.label.eq_ignore_ascii_case(CARD_LABEL);
                let holds_recordings = || self.mount.as_deref().is_some_and(looks_like_card);
                labelled && self.usb.is_none_or(|id| id == READER)
                    || self.usb == Some(READER) && holds_recordings()
            }
        }
    }
}

/// The tools of one operating system.
pub trait VolumeSystem: Send {
    /// Whether the disks of two consoles were seen to be told apart on this system. Until then,
    /// storage is refused while two consoles are connected, whatever the places say.
    const TRIED_WITH_SEVERAL: bool;

    /// The filesystems of the external USB disks.
    fn find(&self) -> Result<Vec<Found>, Error>;
    fn mount(&self, device: &str, read_only: bool) -> Result<(), Error>;
    /// Flushes the volume and lets the console take it back.
    fn release(&self, volume: &Found) -> Result<(), Error>;
    /// Ejects the volume the way the system does for a removable disk: it is let go and its disk
    /// switched off. A program that keeps it is named in the error.
    fn eject(&self, _volume: &Found) -> Result<(), Error> {
        Err(Error::Unsupported(openstentor_i18n::tr_noop!("This system cannot eject the card from here")))
    }
}

/// One volume of one console, from the moment it appears until it is released.
pub struct VolumeStorage<S> {
    system: S,
    owner: Owner,
    kind: VolumeKind,
    read_only: bool,
    /// Volumes that were there before the console was asked for its storage. Only looked up when
    /// another console was met, because nothing else needs it; `None` proves nothing.
    before: Option<Vec<String>>,
    device: Option<String>,
    /// Where the volume was mounted when it was given, and its mark.
    given: Option<(PathBuf, u64)>,
    settle: Duration,
    retry: Duration,
}

impl<S: VolumeSystem> VolumeStorage<S> {
    /// Make it before the console enters transfer mode.
    pub fn new(system: S, owner: Owner, kind: VolumeKind, read_only: bool) -> Self {
        let listed = || system.find().ok().map(|found| found.into_iter().map(|f| f.device).collect());
        let before = if owner.met_another() { listed() } else { None };
        let read_only = read_only || !kind.writable();
        VolumeStorage {
            system,
            owner,
            kind,
            read_only,
            before,
            device: None,
            given: None,
            settle: SETTLE,
            retry: RETRY,
        }
    }

    fn not_owned(&self, doubt: Doubt) -> Error {
        Error::NotOwned { volume: self.kind, doubt }
    }

    fn check_alone(&self) -> Result<(), Error> {
        if !S::TRIED_WITH_SEVERAL && self.owner.is_accompanied() {
            return Err(self.not_owned(Doubt::Untried));
        }
        Ok(())
    }

    fn thing(&self, found: &Found) -> Thing {
        let appeared = self.before.as_ref().is_some_and(|before| !before.contains(&found.device));
        Thing { place: found.place.clone(), appeared }
    }

    /// Those of `found` that belong to the console.
    fn own_of(&self, found: Vec<Found>) -> Result<Vec<Found>, Error> {
        if found.is_empty() {
            return Ok(found);
        }
        self.check_alone()?;
        let things: Vec<Thing> = found.iter().map(|f| self.thing(f)).collect();
        let own = self.owner.own(&things).map_err(|doubt| self.not_owned(doubt))?;
        Ok(found.into_iter().enumerate().filter(|(i, _)| own.contains(i)).map(|(_, f)| f).collect())
    }

    /// The volumes of that kind that belong to the console.
    fn own(&self) -> Result<Vec<Found>, Error> {
        self.own_of(self.system.find()?.into_iter().filter(|f| f.is(self.kind)).collect())
    }

    fn refusal(&self, root: PathBuf) -> Option<Error> {
        match self.kind {
            VolumeKind::PadStorage if looks_like_pad_storage(&root) => None,
            VolumeKind::PadStorage => Some(Error::NotPadStorage(root)),
            VolumeKind::SdCard if looks_like_card(&root) => None,
            VolumeKind::SdCard => Some(Error::NotRecordingCard(root)),
        }
    }

    /// The volume mounted at `root`, tied to the console and to this very plug.
    fn volume(&mut self, root: PathBuf, found: &Found) -> Result<Volume, Error> {
        let mark = mark_of(&root)?;
        self.given = Some((root.clone(), mark));
        let (owner, kind, thing, at) = (self.owner.clone(), self.kind, self.thing(found), root.clone());
        let volume = Volume::new(root, move || {
            let not_owned = |doubt| Error::NotOwned { volume: kind, doubt };
            if !S::TRIED_WITH_SEVERAL && owner.is_accompanied() {
                return Err(not_owned(Doubt::Untried));
            }
            owner.claim(&thing).map_err(not_owned)?;
            match platform::volume_mark(&at) {
                Ok(now) if now == mark => Ok(()),
                _ => Err(Error::Replaced(at.clone())),
            }
        });
        volume.root()?;
        Ok(volume)
    }

    /// The mounted volumes that belong to the console. What is in its card reader without looking like
    /// its card is an error: it may be the card, so nobody says that it is free.
    fn mounted(&self) -> Result<Vec<Found>, Error> {
        let (volumes, others): (Vec<Found>, Vec<Found>) =
            self.system.find()?.into_iter().partition(|f| f.is(self.kind));
        if self.kind == VolumeKind::SdCard && volumes.is_empty() && self.device.is_none() {
            let strangers = others.into_iter().filter(|f| f.usb == Some(READER) && f.mount.is_some());
            if let Some(root) = in_use(self.own_of(strangers.collect()))?.pop().and_then(|f| f.mount) {
                return Err(Error::NotRecordingCard(root));
            }
        }
        in_use(self.own_of(volumes.into_iter().filter(|f| f.mount.is_some()).collect()))
    }

    /// The volume that was given, as long as it is the same one: a second console that arrives
    /// meanwhile does not keep the first one from taking its storage back.
    fn given(&self, device: &str, root: &Path, mark: u64) -> Result<Vec<Found>, Error> {
        let mut found = self.system.find()?;
        found.retain(|f| f.device == device && f.is(self.kind) && f.mount.as_deref() == Some(root));
        if !found.is_empty() && mark_of(root)? != mark {
            found.clear();
        }
        Ok(found)
    }

    /// Releases what `mounted` lists. A volume that was released is not looked for again: on Windows,
    /// looking is enough to mount it. A doubt about whose it is ends at once, a refusal of the system is
    /// tried again.
    fn let_go(&self, mounted: impl Fn() -> Result<Vec<Found>, Error>) -> Result<(), Error> {
        let mut last = Ok(());
        for attempt in 0..RELEASE_ATTEMPTS {
            if attempt > 0 {
                std::thread::sleep(self.retry);
            }
            last = mounted().and_then(|found| found.iter().try_for_each(|f| self.system.release(f)));
            if !matches!(last, Err(Error::Command(_))) {
                return last;
            }
        }
        last
    }
}

impl<S: VolumeSystem> Storage for VolumeStorage<S> {
    fn attach(&mut self, timeout: Duration, cancelled: &dyn Fn() -> bool) -> Result<Volume, Error> {
        let deadline = Instant::now() + timeout;
        let mut first_seen: Option<Instant> = None;
        let mut mount_tried = false;
        let mut reopened = 0;
        let mut blind = 0;
        let mut hesitation = Hesitation::default();
        loop {
            if cancelled() {
                return Err(Error::Cancelled);
            }
            self.check_alone()?;
            let seen = self.own();
            blind = if matches!(seen, Err(Error::Command(_))) { blind + 1 } else { 0 };
            if (1..LOOK_ATTEMPTS).contains(&blind) {
                std::thread::sleep(POLL);
                continue;
            }
            let mut own = hesitation.weigh(seen)?;
            if own.len() > 1 {
                return Err(Error::Ambiguous(own.into_iter().map(|f| f.device).collect()));
            }
            if let Some(found) = own.pop() {
                match found.mount.clone() {
                    Some(root) => {
                        if let Some(refusal) = self.refusal(root.clone()) {
                            return Err(refusal);
                        }
                        self.device = Some(found.device.clone());
                        if self.kind.writable() || !found.writable || reopened == REOPEN_ATTEMPTS {
                            return self.volume(root, &found);
                        }
                        if reopened > 0 {
                            std::thread::sleep(self.retry);
                        }
                        reopened += 1;
                        if self.system.release(&found).is_ok() {
                            mount_tried = true;
                            self.system.mount(&found.device, true)?;
                        }
                        continue;
                    }
                    None => {
                        let seen = *first_seen.get_or_insert_with(Instant::now);
                        if !mount_tried && seen.elapsed() >= MOUNT_GRACE {
                            mount_tried = true;
                            self.system.mount(&found.device, self.read_only)?;
                            self.device = Some(found.device);
                        }
                    }
                }
            }
            if Instant::now() >= deadline {
                return Err(hesitation.or(match self.kind {
                    VolumeKind::PadStorage => Error::VolumeNotFound,
                    VolumeKind::SdCard => Error::CardNotFound,
                }));
            }
            std::thread::sleep(POLL);
        }
    }

    fn detach(&mut self) -> Result<(), Error> {
        let Some(device) = self.device.clone() else { return Ok(()) };
        self.let_go(|| match &self.given {
            Some((root, mark)) => self.given(&device, root, *mark),
            None => Ok(self.mounted()?.into_iter().filter(|f| f.device == device).collect()),
        })?;
        (self.device, self.given) = (None, None);
        Ok(())
    }

    fn release(&mut self) -> Result<(), Error> {
        if self.mounted().is_ok_and(|found| found.is_empty()) {
            std::thread::sleep(self.settle);
        }
        self.let_go(|| self.mounted())?;
        (self.device, self.given) = (None, None);
        Ok(())
    }

    fn inspect(&mut self) -> Option<crate::cardcare::Computer> {
        if self.kind != VolumeKind::SdCard {
            return None;
        }
        let own = self.own().ok()?;
        let [card] = own.as_slice() else { return None };
        card.mount.as_ref()?;
        Some(crate::cardcare::Computer {
            filesystem: Some(card.filesystem.clone()).filter(|f| !f.is_empty()),
            ..Default::default()
        })
    }

    fn eject(&mut self) -> Result<(), Error> {
        if self.kind != VolumeKind::SdCard {
            return Err(Error::Unsupported(openstentor_i18n::tr_noop!(
                "Only the console's SD card can be ejected"
            )));
        }
        let own = self.own()?;
        if own.is_empty() {
            return Err(Error::CardNotFound);
        }
        own.iter().try_for_each(|found| self.system.eject(found))?;
        (self.device, self.given) = (None, None);
        Ok(())
    }
}

fn mark_of(root: &Path) -> Result<u64, Error> {
    platform::volume_mark(root).map_err(|e| Error::Io(format!("cannot read {}: {e}", root.display())))
}

fn text(value: &Json, key: &str) -> String {
    value.get(key).and_then(Json::as_str).map(str::trim).unwrap_or_default().to_string()
}

/// True for a drive letter such as `E:`.
pub fn is_drive(name: &str) -> bool {
    matches!(name.as_bytes(), [letter, b':'] if letter.is_ascii_alphabetic())
}

/// `USB\VID_05E3&PID_0764\...` gives `(0x05e3, 0x0764)`.
fn usb_identity(device_id: &str) -> Option<(u16, u16)> {
    let upper = device_id.to_ascii_uppercase();
    let number = |key: &str| {
        let start = upper.find(key)? + key.len();
        u16::from_str_radix(upper.get(start..start + 4)?, 16).ok()
    };
    Some((number("VID_")?, number("PID_")?))
}

/// Reads the list the Windows script prints.
pub fn from_wmi(json: &str) -> Result<Vec<Found>, Error> {
    let list: Json = serde_json::from_str(json.trim_start_matches('\u{feff}').trim())
        .map_err(|e| Error::Command(format!("cannot read the list of disks: {e}")))?;
    Ok(list
        .as_array()
        .into_iter()
        .flatten()
        .filter(|v| is_drive(&text(v, "drive")))
        .map(|v| {
            let device = text(v, "drive");
            Found {
                model: text(v, "model"),
                label: text(v, "label"),
                filesystem: text(v, "filesystem").to_lowercase(),
                usb: usb_identity(&text(v, "parent")),
                place: Place::in_container(&text(v, "container")),
                mount: Some(PathBuf::from(format!("{device}\\"))),
                writable: false,
                device,
            }
        })
        .collect())
}

/// The disks of `diskutil list`, with the filesystems each of them holds. A disk without a
/// partition table is its own filesystem.
pub fn from_diskutil_list(list: &Json) -> Vec<(String, Vec<String>)> {
    list.get("AllDisksAndPartitions")
        .and_then(Json::as_array)
        .into_iter()
        .flatten()
        .filter_map(|disk| {
            let name = text(disk, "DeviceIdentifier");
            let parts: Vec<String> = disk
                .get("Partitions")
                .and_then(Json::as_array)
                .into_iter()
                .flatten()
                .map(|p| text(p, "DeviceIdentifier"))
                .filter(|p| !p.is_empty())
                .collect();
            let filesystems = if parts.is_empty() { vec![name.clone()] } else { parts };
            (!name.is_empty()).then_some((name, filesystems))
        })
        .collect()
}

/// Reads `diskutil info` of a filesystem, `disk` being the same for the disk that holds it.
/// `None` when the disk is not a USB one.
pub fn from_diskutil_info(disk: &Json, volume: &Json) -> Option<Found> {
    if !text(disk, "BusProtocol").eq_ignore_ascii_case("usb") {
        return None;
    }
    let mount = text(volume, "MountPoint");
    let model = [text(disk, "MediaName"), text(disk, "IORegistryEntryName")].join(" ");
    let device = text(volume, "DeviceIdentifier");
    (!device.is_empty()).then(|| Found {
        device,
        model,
        label: text(volume, "VolumeName"),
        filesystem: text(volume, "FilesystemType").to_lowercase(),
        usb: None,
        place: None,
        writable: volume.get("WritableVolume").and_then(Json::as_bool).unwrap_or(false),
        mount: (!mount.is_empty()).then(|| PathBuf::from(mount)),
    })
}

/// The disks that `geom disk list` describes, each with the description its provider gives:
/// `("da0", "Linux File-Stor Gadget")`.
pub fn from_geom_disks(text: &str) -> Vec<(String, String)> {
    let mut disk: Option<&str> = None;
    let mut found = Vec::new();
    for line in text.lines().map(str::trim) {
        if let Some(name) = line.strip_prefix("Geom name:") {
            disk = Some(name.trim());
        } else if let (Some(disk), Some(descr)) = (disk, line.strip_prefix("descr:")) {
            found.push((disk.to_string(), descr.trim().to_string()));
        }
    }
    found
}

/// The disk a device such as `da0s1` or `da10p2` belongs to: `da0`, `da10`.
fn disk_of(device: &str) -> &str {
    let letters = device.find(|c: char| !c.is_ascii_alphabetic()).unwrap_or(device.len());
    let end = device[letters..].find(|c: char| !c.is_ascii_digit()).map_or(device.len(), |i| letters + i);
    &device[..end]
}

/// The mounted filesystems of `mount -p` that sit on one of `disks`, the output of
/// [`from_geom_disks`]. Nothing is known of a disk that is not mounted.
pub fn from_mount_list(text: &str, disks: &[(String, String)]) -> Vec<Found> {
    text.lines()
        .filter_map(|line| {
            let mut fields = line.split_whitespace();
            let (device, mount, filesystem) = (fields.next()?, fields.next()?, fields.next()?);
            let device = device.strip_prefix("/dev/")?;
            let (_, model) = disks.iter().find(|(disk, _)| disk == disk_of(device))?;
            Some(Found {
                device: device.to_string(),
                model: model.clone(),
                filesystem: filesystem.to_lowercase(),
                mount: Some(PathBuf::from(mount.replace("\\040", " "))),
                ..Found::default()
            })
        })
        .collect()
}

/// A disk as the USB bus of macOS shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UsbDisk {
    /// `disk4`.
    pub disk: String,
    pub usb: Option<(u16, u16)>,
    pub place: Option<Place>,
}

/// The number that starts a text such as `0x14110000 / 3` or `0x05e3  (Genesys Logic, Inc.)`.
fn leading_hex(value: &str) -> Option<u32> {
    u32::from_str_radix(value.split_whitespace().next()?.strip_prefix("0x")?, 16).ok()
}

/// The disks in the output of `system_profiler SPUSBDataType -json`, with the device that holds each.
pub fn from_system_profiler(json: &Json) -> Vec<UsbDisk> {
    fn visit(entry: &Json, out: &mut Vec<UsbDisk>) {
        let id = |key: &str| leading_hex(&text(entry, key)).and_then(|id| u16::try_from(id).ok());
        let list = |key: &str| entry.get(key).and_then(Json::as_array).into_iter().flatten();
        out.extend(list("Media").map(|media| text(media, "bsd_name")).filter(|disk| !disk.is_empty()).map(
            |disk| UsbDisk {
                disk,
                usb: id("vendor_id").zip(id("product_id")),
                place: leading_hex(&text(entry, "location_id")).and_then(Place::at_location),
            },
        ));
        list("_items").for_each(|item| visit(item, out));
    }
    let mut out = Vec::new();
    let buses = json.get("SPUSBDataType").and_then(Json::as_array).into_iter().flatten();
    buses.for_each(|bus| visit(bus, &mut out));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};

    use crate::place::Census;
    use crate::transport::scripted::{Device, ScriptedBus};

    fn gadget(mount: Option<PathBuf>) -> Found {
        Found {
            device: "E:".into(),
            model: "Linux File-Stor Gadget USB Device".into(),
            filesystem: "fat32".into(),
            mount,
            ..Found::default()
        }
    }

    #[test]
    fn windows_disks_are_read_and_sorted_out() {
        let json = r#"[
            {"model":"Linux File-Stor Gadget USB Device","drive":"E:","filesystem":"FAT32","label":"","parent":"USB\\VID_19F7&PID_0094&MI_05\\7&1"},
            {"model":"Generic STORAGE DEVICE USB Device","drive":"F:","filesystem":"exFAT","label":"RodeCaster","parent":"USB\\VID_05E3&PID_0764\\0001"},
            {"model":"Holiday pictures","drive":"G:","filesystem":"exFAT","label":"RodeCaster","parent":"USB\\VID_0781&PID_5581\\9"},
            {"model":"Odd","drive":"nothing","filesystem":null,"label":null,"parent":null}]"#;
        let found = from_wmi(json).expect("list");
        assert_eq!(found.len(), 3);
        assert_eq!(found[0].mount.as_deref(), Some(Path::new("E:\\")));
        let of = |kind| found.iter().filter(|f| f.is(kind)).map(|f| f.device.as_str()).collect::<Vec<_>>();
        assert_eq!(of(VolumeKind::PadStorage), ["E:"]);
        assert_eq!(of(VolumeKind::SdCard), ["F:"]);
        assert!(from_wmi("[]").expect("empty").is_empty());
        assert!(from_wmi("not json").is_err());
        assert_eq!(found[0].place, None, "a script without the container proves nothing");
        let named = r#"[{"model":"x","drive":"E:","container":"5c33f1b8-9f2e-5c5b-a1d0-2f6b5c0d1e2f"}]"#;
        let found = from_wmi(named).expect("list");
        assert_eq!(found[0].place, Place::in_container("5c33f1b8-9f2e-5c5b-a1d0-2f6b5c0d1e2f"));
    }

    #[test]
    fn macos_says_which_usb_device_holds_a_disk() {
        let json: Json = serde_json::from_str(
            r#"{"SPUSBDataType":[{"_name":"USB31Bus","_items":[{"_name":"USB2.0 Hub","location_id":"0x14100000 / 1",
                "_items":[
                  {"_name":"RODECaster Pro II","location_id":"0x14110000 / 3","vendor_id":"0x19f7  (RODE)",
                   "product_id":"0x0094","Media":[{"_name":"File-Stor Gadget","bsd_name":"disk4"}]},
                  {"_name":"USB Storage","location_id":"0x14120000 / 4","vendor_id":"0x05e3  (Genesys Logic, Inc.)",
                   "product_id":"0x0764","Media":[{"bsd_name":"disk5"}]},
                  {"_name":"Keyboard","location_id":"0x14130000 / 5","vendor_id":"apple_vendor_id"}]}]}]}"#,
        )
        .expect("json");
        let disks = from_system_profiler(&json);
        let expected = [
            UsbDisk {
                disk: "disk4".into(),
                usb: Some((0x19f7, 0x0094)),
                place: Place::at_location(0x1411_0000),
            },
            UsbDisk {
                disk: "disk5".into(),
                usb: Some((0x05e3, 0x0764)),
                place: Place::at_location(0x1412_0000),
            },
        ];
        assert_eq!(disks, expected);
        assert!(from_system_profiler(&Json::Null).is_empty());
    }

    #[test]
    fn macos_disks_are_read_and_sorted_out() {
        let list: Json = serde_json::from_str(
            r#"{"AllDisksAndPartitions":[
                {"DeviceIdentifier":"disk4","Content":""},
                {"DeviceIdentifier":"disk5","Partitions":[{"DeviceIdentifier":"disk5s1"}]}]}"#,
        )
        .expect("json");
        let disks = from_diskutil_list(&list);
        assert_eq!(disks[0], ("disk4".to_string(), vec!["disk4".to_string()]));
        assert_eq!(disks[1].1, ["disk5s1"]);
        let disk: Json =
            serde_json::from_str(r#"{"BusProtocol":"USB","MediaName":"File-Stor Gadget"}"#).expect("json");
        let volume: Json = serde_json::from_str(
            r#"{"DeviceIdentifier":"disk4","FilesystemType":"msdos","MountPoint":"/Volumes/NO NAME"}"#,
        )
        .expect("json");
        let found = from_diskutil_info(&disk, &volume).expect("a USB volume");
        assert!(found.is(VolumeKind::PadStorage));
        assert!(!found.is(VolumeKind::SdCard));
        assert_eq!(found.mount.as_deref(), Some(Path::new("/Volumes/NO NAME")));
        let internal: Json =
            serde_json::from_str(r#"{"BusProtocol":"PCI-Express","MediaName":"File-Stor Gadget"}"#)
                .expect("json");
        assert_eq!(from_diskutil_info(&internal, &volume), None);
    }

    #[test]
    fn only_drive_letters_reach_the_volume_controls() {
        assert!(is_drive("E:"));
        for bad in ["E", "E:\\", "E:'; rm", "1:", "", "EE:"] {
            assert!(!is_drive(bad), "{bad}");
        }
    }

    /// The disks of a computer; the parameter says whether two consoles were tried on it.
    #[derive(Clone, Default)]
    struct Fake<const TRIED: bool> {
        found: Arc<Mutex<Vec<Found>>>,
        released: Arc<Mutex<Vec<String>>>,
        /// A program uses the volumes: they cannot be released.
        busy: Arc<AtomicBool>,
    }

    impl<const TRIED: bool> VolumeSystem for Fake<TRIED> {
        const TRIED_WITH_SEVERAL: bool = TRIED;

        fn find(&self) -> Result<Vec<Found>, Error> {
            Ok(self.found.lock().expect("lock").clone())
        }

        fn mount(&self, device: &str, read_only: bool) -> Result<(), Error> {
            let mut found = self.found.lock().expect("lock");
            found.iter_mut().filter(|f| f.device == device).for_each(|f| {
                f.mount = Some(PathBuf::from(&f.model));
                f.writable = !read_only;
            });
            Ok(())
        }

        /// The model of a test disk is where it is mounted.
        fn release(&self, volume: &Found) -> Result<(), Error> {
            if self.busy.load(Ordering::SeqCst) {
                return Err(Error::Command("a program still uses the volume".into()));
            }
            self.released.lock().expect("lock").push(volume.device.clone());
            let mut found = self.found.lock().expect("lock");
            found.iter_mut().filter(|f| f.device == volume.device).for_each(|f| f.mount = None);
            Ok(())
        }
    }

    /// A computer with consoles and their disks.
    struct Desk<const TRIED: bool> {
        dir: tempfile::TempDir,
        bus: ScriptedBus,
        census: Census,
        disks: Fake<TRIED>,
    }

    impl<const TRIED: bool> Desk<TRIED> {
        fn new() -> Self {
            Desk {
                dir: tempfile::tempdir().expect("temp dir"),
                bus: ScriptedBus::new(),
                census: Census::default(),
                disks: Fake::default(),
            }
        }

        fn plug(&self, serial: &str, port: &str) -> Device {
            let device = self.bus.plug(0x0094, serial, port);
            self.census.note(&crate::discovery::Bus::scan(&self.bus));
            device
        }

        /// A pad storage called `name`, plugged in at `place` when it is known.
        fn lend(&self, name: &str, place: Option<&str>) -> PathBuf {
            let root = self.dir.path().join(name.trim_end_matches(':'));
            std::fs::create_dir_all(root.join("pads/1")).expect("folders");
            let found =
                Found { device: name.into(), place: place.map(Place::new), ..gadget(Some(root.clone())) };
            self.disks.found.lock().expect("lock").push(found);
            root
        }

        fn storage(&self, device: &Device) -> VolumeStorage<Fake<TRIED>> {
            let owner = Owner::new(
                Arc::new(self.bus.clone()),
                self.census.clone(),
                device.console().expect("console"),
            );
            self.storage_of(owner, VolumeKind::PadStorage)
        }

        fn storage_of(&self, owner: Owner, kind: VolumeKind) -> VolumeStorage<Fake<TRIED>> {
            let storage = VolumeStorage::new(self.disks.clone(), owner, kind, false);
            VolumeStorage { settle: Duration::ZERO, retry: Duration::ZERO, ..storage }
        }

        /// A disk in the card reader of a console, mounted for writing by the desktop.
        fn insert(&self, device: &str, label: &str, folder: &str) -> PathBuf {
            let root = self.dir.path().join(device.trim_end_matches(':'));
            std::fs::create_dir_all(root.join(folder)).expect("folders");
            self.disks.found.lock().expect("lock").push(Found {
                device: device.into(),
                model: root.to_string_lossy().into_owned(),
                label: label.into(),
                filesystem: "exfat".into(),
                usb: Some(READER),
                place: None,
                mount: Some(root.clone()),
                writable: true,
            });
            root
        }

        fn card(&self, device: &Device) -> VolumeStorage<Fake<TRIED>> {
            let console = device.console().expect("console");
            let owner = Owner::new(Arc::new(self.bus.clone()), self.census.clone(), console);
            self.storage_of(owner, VolumeKind::SdCard)
        }

        fn released(&self) -> Vec<String> {
            self.disks.released.lock().expect("lock").clone()
        }
    }

    fn attach<S: VolumeSystem>(storage: &mut VolumeStorage<S>) -> Result<PathBuf, Error> {
        storage.attach(Duration::ZERO, &|| false)?.root().map(Path::to_path_buf)
    }

    fn doubt(doubt: Doubt) -> Error {
        Error::NotOwned { volume: VolumeKind::PadStorage, doubt }
    }

    #[test]
    fn a_volume_is_used_then_released_once() {
        let desk = Desk::<false>::new();
        let mut storage = desk.storage(&desk.plug("A", "1-1"));
        let root = desk.lend("E:", None);
        assert_eq!(attach(&mut storage), Ok(root));
        storage.detach().expect("released");
        storage.detach().expect("nothing left to release");
        assert_eq!(desk.released(), ["E:"]);
    }

    #[test]
    fn a_stranger_disk_is_neither_used_nor_released() {
        let desk = Desk::<false>::new();
        let console = desk.plug("A", "1-1");
        desk.disks.found.lock().expect("lock").push(gadget(Some(desk.dir.path().into())));
        let mut storage = desk.storage(&console);
        assert!(matches!(attach(&mut storage), Err(Error::NotPadStorage(_))));
        storage.detach().expect("nothing to release");
        assert!(desk.released().is_empty());
        desk.disks.found.lock().expect("lock").clear();
        assert_eq!(attach(&mut storage), Err(Error::VolumeNotFound));
    }

    #[test]
    fn two_consoles_are_refused_where_it_was_never_tried() {
        let desk = Desk::<false>::new();
        let (a, b) = (desk.plug("A", "1-1"), desk.plug("B", "1-2"));
        desk.lend("E:", Some("1-1"));
        let mut storage = desk.storage(&a);
        assert_eq!(attach(&mut storage), Err(doubt(Doubt::Untried)), "even when the place proves it");
        assert_eq!(storage.release(), Err(doubt(Doubt::Untried)), "the console is not told it is free");
        assert!(desk.released().is_empty());
        b.unplug();
        assert!(attach(&mut storage).is_ok(), "the place still proves it once the other one is gone");
    }

    #[test]
    fn the_second_console_stops_a_copy_where_it_was_never_tried() {
        let desk = Desk::<false>::new();
        let mut storage = desk.storage(&desk.plug("A", "1-1"));
        desk.lend("E:", None);
        let volume = storage.attach(Duration::ZERO, &|| false).expect("alone");
        desk.plug("B", "1-2");
        assert_eq!(volume.root().map(Path::to_path_buf), Err(doubt(Doubt::Untried)));
        storage.detach().expect("what was given is taken back");
        assert_eq!(desk.released(), ["E:"]);
    }

    #[test]
    fn a_volume_that_took_the_place_of_the_given_one_is_left_alone() {
        let desk = Desk::<false>::new();
        let mut storage = desk.storage(&desk.plug("A", "1-1"));
        desk.lend("E:", None);
        attach(&mut storage).expect("alone");
        storage.given.as_mut().expect("given").1 ^= 1;
        storage.detach().expect("nothing of ours is left");
        assert!(desk.released().is_empty());
    }

    #[test]
    fn places_tell_two_consoles_apart_where_it_was_tried() {
        let desk = Desk::<true>::new();
        let (a, b) = (desk.plug("A", "1-1"), desk.plug("B", "1-2"));
        let (_, root) = (desk.lend("E:", Some("1-1")), desk.lend("F:", Some("1-2")));
        let mut storage = desk.storage(&b);
        assert_eq!(attach(&mut storage), Ok(root));
        storage.release().expect("released");
        assert_eq!(desk.released(), ["F:"], "the disk of the other console is left alone");
        let mut first = desk.storage(&a);
        desk.disks.found.lock().expect("lock").iter_mut().for_each(|f| f.place = None);
        assert_eq!(attach(&mut first), Err(doubt(Doubt::Unknown)));
    }

    #[test]
    fn what_a_previous_run_left_mounted_is_released() {
        let desk = Desk::<false>::new();
        let console = desk.plug("A", "1-1");
        let pads = desk.lend("E:", None);
        desk.storage(&console).release().expect("released");
        desk.insert("F:", "RodeCaster", "RODECaster");
        desk.card(&console).release().expect("released");
        assert_eq!(desk.released(), ["E:", "F:"]);
        assert!(pads.is_dir(), "nothing is deleted");
        desk.storage(&console).release().expect("nothing is mounted any more");
        assert_eq!(desk.released().len(), 2);
    }

    #[test]
    fn a_volume_in_use_is_never_said_to_be_free() {
        let desk = Desk::<false>::new();
        let console = desk.plug("A", "1-1");
        desk.lend("E:", None);
        desk.disks.busy.store(true, Ordering::SeqCst);
        let mut storage = desk.storage(&console);
        assert!(matches!(storage.release(), Err(Error::Command(why)) if why.contains("still uses")));
        attach(&mut storage).expect("it can be read");
        assert!(storage.detach().is_err());
        desk.disks.busy.store(false, Ordering::SeqCst);
        storage.release().expect("released");
        assert_eq!(desk.released(), ["E:"]);
    }

    #[test]
    fn a_card_is_mounted_again_read_only_before_it_is_read() {
        let desk = Desk::<false>::new();
        let console = desk.plug("A", "1-1");
        let root = desk.insert("disk5s1", "RodeCaster", "RODECaster");
        assert_eq!(attach(&mut desk.card(&console)), Ok(root));
        assert_eq!(desk.released(), ["disk5s1"]);
        assert!(!desk.disks.found.lock().expect("lock")[0].writable);
    }

    #[test]
    fn a_disk_in_the_reader_that_may_be_the_card_is_not_said_to_be_free() {
        let desk = Desk::<false>::new();
        let console = desk.plug("A", "1-1");
        let root = desk.insert("F:", "PHOTOS", "holidays");
        assert_eq!(desk.card(&console).release(), Err(Error::NotRecordingCard(root)));
        assert!(desk.released().is_empty());
    }

    #[test]
    fn a_disk_left_by_a_console_that_has_gone_is_refused() {
        let desk = Desk::<false>::new();
        let (a, b) = (desk.plug("A", "1-1"), desk.plug("B", "1-2"));
        desk.lend("E:", None);
        b.unplug();
        let mut storage = desk.storage(&a);
        assert_eq!(attach(&mut storage), Err(doubt(Doubt::Former)));
        desk.lend("F:", None);
        assert!(attach(&mut storage).is_ok(), "it appeared after the console was asked for it");
    }

    #[test]
    fn freebsd_disks_and_mounts_are_read() {
        let geom = "Geom name: ada0\nProviders:\n1. Name: ada0\n   descr: Samsung SSD\n\nGeom name: da0\nProviders:\n1. Name: da0\n   Mediasize: 536870912 (512M)\n   descr: Linux File-Stor Gadget\n   ident: 123\n";
        let disks = from_geom_disks(geom);
        assert_eq!(
            disks,
            [
                ("ada0".to_string(), "Samsung SSD".to_string()),
                ("da0".to_string(), "Linux File-Stor Gadget".to_string())
            ]
        );
        let mounts = "/dev/ada0p2 / ufs rw 1 1\n/dev/da0s1 /media/pads msdosfs rw,nosuid 0 0\ndevfs /dev devfs rw 0 0\n/dev/da7s1 /mnt/other msdosfs rw 0 0\n";
        let found = from_mount_list(mounts, &disks[1..]);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].device, "da0s1");
        assert_eq!(found[0].mount.as_deref(), Some(Path::new("/media/pads")));
        assert!(found[0].is(VolumeKind::PadStorage));
        assert!(!found[0].is(VolumeKind::SdCard));
        assert_eq!(disk_of("da10p2"), "da10");
        assert_eq!(disk_of("da0"), "da0");
        assert_eq!(disk_of("ada0s1a"), "ada0");
    }
}
