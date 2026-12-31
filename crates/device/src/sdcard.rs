//! The console's SD card as it appears on this computer in transfer mode 1.
//!
//! The card is not the console's pad gadget: it is a separate USB card reader (Genesys Logic
//! `05e3:0764`) holding an exFAT volume labelled `RodeCaster` with the recordings in
//! `RODECaster/<n> - <date>/`. Because that identity is shared by plain card readers, a disk is
//! only used when it has the reader's USB identity **and** a `RODECaster` folder. A disk with the
//! identity but another label is never mounted; one that is mounted and has no such folder is
//! refused. No other disk of the computer is looked at.
//!
//! With two consoles the reader has to be proven to hang on the one that was asked for its card: see
//! [`crate::place`].
//!
//! Nothing here writes files to the card. The desktop, however, mounts it by itself as soon as the
//! console lends it, and for writing. [`SdCard`] then unmounts it and mounts it again read-only
//! before reading; a card that another program is using at that moment is read as it is.
//!
//! The console must not take its card back while this computer has it mounted, whoever mounted it:
//! [`Storage::release`] looks for it on the computer and answers `Ok` only once it is unmounted.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::cardcare::{self, Computer};
use crate::place::{Owner, Thing};
use crate::transfer::plugs::{Identity, Mounted, Plugs, Sysfs};
use crate::transfer::{Claimant, Error, Hesitation, Storage, Volume, VolumeKind, find_program, in_use, run};

pub const READER_VENDOR_ID: u16 = 0x05e3;
pub const READER_PRODUCT_ID: u16 = 0x0764;
/// Folder at the root of the card that holds the recordings.
pub const RECORDINGS_DIR: &str = "RODECaster";
/// Label the console gives the card.
pub const CARD_LABEL: &str = "RodeCaster";

const FILE_SYSTEMS: [&str; 2] = ["exfat", "vfat"];
const UNMOUNT_ATTEMPTS: u32 = 5;
/// Times a card the desktop mounted for writing is asked to be unmounted before it is read as it is.
const REOPEN_ATTEMPTS: u32 = 3;

/// A filesystem of a disk that has the card reader's USB identity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    pub device: String,
    pub label: String,
    pub mountpoint: Option<PathBuf>,
}

impl Candidate {
    /// Whether the label is the console's, which is what allows mounting it to look inside.
    pub fn labelled(&self) -> bool {
        self.label.eq_ignore_ascii_case(CARD_LABEL)
    }

    /// Labelled like a console's card, or mounted with its folder inside.
    fn is_card(&self) -> bool {
        self.labelled() || self.mountpoint.as_deref().is_some_and(looks_like_card)
    }
}

/// True when the volume mounted at `root` holds the console's recordings folder.
pub fn looks_like_card(root: &Path) -> bool {
    root.join(RECORDINGS_DIR).is_dir()
}

fn field<'a>(device: &'a serde_json::Value, name: &str) -> &'a str {
    device.get(name).and_then(serde_json::Value::as_str).map(str::trim).unwrap_or_default()
}

/// The filesystems of `lsblk -J -o NAME,PATH,TYPE,TRAN,FSTYPE,LABEL,MOUNTPOINT` that belong to a
/// USB disk whose identity, given by `usb_id` from the disk's kernel name, is the card reader's.
pub fn candidates(
    lsblk_json: &str,
    usb_id: &dyn Fn(&str) -> Option<(u16, u16)>,
) -> Result<Vec<Candidate>, Error> {
    let json: serde_json::Value = serde_json::from_str(lsblk_json)
        .map_err(|e| Error::Command(format!("cannot read the output of lsblk: {e}")))?;
    let mut found = Vec::new();
    for disk in json.get("blockdevices").and_then(serde_json::Value::as_array).into_iter().flatten() {
        if field(disk, "type") != "disk" || field(disk, "tran") != "usb" {
            continue;
        }
        if usb_id(field(disk, "name")) != Some((READER_VENDOR_ID, READER_PRODUCT_ID)) {
            continue;
        }
        let children = disk.get("children").and_then(serde_json::Value::as_array);
        for part in std::iter::once(disk).chain(children.into_iter().flatten()) {
            let kind = field(part, "fstype").to_ascii_lowercase();
            if !FILE_SYSTEMS.contains(&kind.as_str()) || field(part, "path").is_empty() {
                continue;
            }
            let mount = field(part, "mountpoint");
            found.push(Candidate {
                device: field(part, "path").to_string(),
                label: field(part, "label").to_string(),
                mountpoint: (!mount.is_empty()).then(|| PathBuf::from(mount)),
            });
        }
    }
    Ok(found)
}

/// USB `(vendor, product)` of the disk called `name` (such as `sdb`), read from `sysfs`: the
/// nearest ancestor of the disk's device that has `idVendor` and `idProduct`.
pub fn usb_identity(sysfs: &Path, name: &str) -> Option<(u16, u16)> {
    if name.is_empty() || name.contains('/') {
        return None;
    }
    let device = std::fs::canonicalize(sysfs.join("class/block").join(name)).ok()?;
    let hex = |dir: &Path, file: &str| {
        let text = std::fs::read_to_string(dir.join(file)).ok()?;
        u16::from_str_radix(text.trim(), 16).ok()
    };
    device.ancestors().find_map(|dir| Some((hex(dir, "idVendor")?, hex(dir, "idProduct")?)))
}

/// What to do with the candidates found at one moment.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Decision {
    /// Mounted already, with their device: look inside each one for the recordings folder.
    pub check: Vec<(PathBuf, String)>,
    /// Not mounted and labelled like the console's card: the one to mount read-only, then look
    /// inside.
    pub mount: Option<String>,
}

/// Decides which candidates to use. An unmounted disk is only used when its label is the console's.
pub fn decide(found: &[Candidate]) -> Decision {
    Decision {
        check: found.iter().filter_map(|c| Some((c.mountpoint.clone()?, c.device.clone()))).collect(),
        mount: found.iter().find(|c| c.mountpoint.is_none() && c.labelled()).map(|c| c.device.clone()),
    }
}

/// True when a disk with the card reader's identity is there, even if its content is not known yet.
pub fn reader_present(lsblk_json: &str, usb_id: &dyn Fn(&str) -> Option<(u16, u16)>) -> Result<bool, Error> {
    let json: serde_json::Value = serde_json::from_str(lsblk_json)
        .map_err(|e| Error::Command(format!("cannot read the output of lsblk: {e}")))?;
    let disks = json.get("blockdevices").and_then(serde_json::Value::as_array);
    Ok(disks.into_iter().flatten().any(|disk| {
        field(disk, "type") == "disk"
            && field(disk, "tran") == "usb"
            && usb_id(field(disk, "name")) == Some((READER_VENDOR_ID, READER_PRODUCT_ID))
    }))
}

/// Whether `device` is mounted somewhere in a way that allows writing, from the text of
/// `/proc/self/mountinfo`. A device that is not in it counts as writable: nothing proves otherwise.
pub fn mounted_for_writing(mountinfo: &str, device: &str) -> bool {
    let read_only = |options: Option<&str>| options.is_some_and(|o| o.split(',').any(|o| o == "ro"));
    let mut mounts = mountinfo
        .lines()
        .filter_map(|line| {
            let (mount, system) = line.split_once(" - ")?;
            let mut system = system.split(' ').skip(1);
            (system.next()? == device).then(|| read_only(mount.split(' ').nth(5)) || read_only(system.next()))
        })
        .peekable();
    mounts.peek().is_none() || mounts.any(|read_only| !read_only)
}

/// The disks of this computer, as far as the card needs them. [`SystemDisks`] is the real one;
/// [`SimulatedReader`](crate::simulator::SimulatedReader) plays a desktop in tests.
pub trait Disks: Plugs + Send {
    /// The filesystems of the disks that have the card reader's identity.
    fn candidates(&mut self) -> Result<Vec<Candidate>, Error>;
    /// Whether a disk has the card reader's identity, even if its content is not known yet.
    fn reader_present(&mut self) -> Result<bool, Error>;
    fn mounted_for_writing(&mut self, device: &str) -> bool;
    /// Sends what other programs may have written at `root` to the disk.
    fn sync(&mut self, root: &Path);
    fn mount_read_only(&mut self, device: &str) -> Result<(), Error>;
    fn unmount(&mut self, device: &str) -> Result<(), Error>;
    /// What can be read of the filesystem `device`, mounted at `mountpoint` or not, without writing.
    fn facts(&mut self, _device: &str, _mountpoint: Option<&Path>) -> Option<Computer> {
        None
    }
    /// The programs that hold something under `root`.
    fn holders(&mut self, _root: &Path) -> Vec<String> {
        Vec::new()
    }
    /// Asks the system to switch the disk that holds `device` off, once nothing is mounted.
    fn power_off(&mut self, _device: &str) -> Result<(), Error> {
        Ok(())
    }
}

/// The disks reached through `lsblk` and `udisksctl`.
#[derive(Debug, Default)]
pub struct SystemDisks;

impl SystemDisks {
    /// `udisksctl` arguments that mount `device` read-only.
    pub fn mount_args(device: &str) -> Vec<String> {
        ["mount", "--no-user-interaction", "-b", device, "-o", "ro"].iter().map(|s| s.to_string()).collect()
    }

    fn lsblk() -> Result<String, Error> {
        run("lsblk", &["-J", "-o", "NAME,PATH,TYPE,TRAN,FSTYPE,LABEL,MOUNTPOINT"])
    }
}

impl Plugs for SystemDisks {
    fn present() -> Vec<Identity> {
        Sysfs::present()
    }

    fn thing(device: &str, before: &[Identity]) -> Thing {
        Sysfs::thing(device, before)
    }

    fn mounted(root: &Path) -> Result<Mounted, Error> {
        Sysfs::mounted(root)
    }
}

fn system_identity(name: &str) -> Option<(u16, u16)> {
    usb_identity(Path::new("/sys"), name)
}

impl Disks for SystemDisks {
    fn candidates(&mut self) -> Result<Vec<Candidate>, Error> {
        candidates(&SystemDisks::lsblk()?, &system_identity)
    }

    fn reader_present(&mut self) -> Result<bool, Error> {
        reader_present(&SystemDisks::lsblk()?, &system_identity)
    }

    fn mounted_for_writing(&mut self, device: &str) -> bool {
        let mounts = std::fs::read_to_string("/proc/self/mountinfo").unwrap_or_default();
        mounted_for_writing(&mounts, device)
    }

    fn sync(&mut self, root: &Path) {
        if let Some(sync) = find_program("sync") {
            let _ = Command::new(sync).arg("-f").arg(root).stdin(Stdio::null()).output();
        }
    }

    fn mount_read_only(&mut self, device: &str) -> Result<(), Error> {
        let args = SystemDisks::mount_args(device);
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        run("udisksctl", &args).map(|_| ())
    }

    fn unmount(&mut self, device: &str) -> Result<(), Error> {
        run("udisksctl", &["unmount", "--no-user-interaction", "-b", device]).map(|_| ())
    }

    fn facts(&mut self, device: &str, mountpoint: Option<&Path>) -> Option<Computer> {
        let listing = run("lsblk", &["-b", "-J", "-o", "PATH,FSTYPE,SIZE,RO,MOUNTPOINT"]).ok()?;
        let (facts, _) = cardcare::computer_from_lsblk(&listing, device)?;
        let quiet = mountpoint.is_none() || !self.mounted_for_writing(device);
        let sector = if quiet { cardcare::read_boot_sector(Path::new(device)) } else { None };
        Some(cardcare::with_boot_sector(facts, sector.as_deref()))
    }

    fn holders(&mut self, root: &Path) -> Vec<String> {
        cardcare::holders_of(root)
    }

    fn power_off(&mut self, device: &str) -> Result<(), Error> {
        let whole = cardcare::whole_disk(device)
            .ok_or_else(|| Error::Command(format!("cannot tell which disk holds {device}")))?;
        run("udisksctl", &["power-off", "--no-user-interaction", "-b", &whole]).map(|_| ())
    }
}

/// How long to wait between two looks at the disks.
#[derive(Clone, Copy, Debug)]
pub struct Waits {
    pub poll: Duration,
    /// Time the desktop has to mount the card by itself.
    pub automount: Duration,
    /// Before a card that is in use is asked to be unmounted again.
    pub retry: Duration,
    /// The card must stay unmounted this long before it counts as released: when the console has
    /// just lent it, the desktop may still be about to mount it.
    pub settle: Duration,
}

impl Waits {
    pub const REAL: Waits = Waits {
        poll: Duration::from_millis(250),
        automount: Duration::from_secs(3),
        retry: Duration::from_secs(1),
        settle: Duration::from_secs(1),
    };

    /// No waiting, for a simulated desktop.
    pub const NONE: Waits = Waits {
        poll: Duration::from_millis(1),
        automount: Duration::ZERO,
        retry: Duration::ZERO,
        settle: Duration::ZERO,
    };
}

/// The SD card of one console on this computer. It is read-only here: see the top of the module.
#[derive(Debug)]
pub struct SdCard<D = SystemDisks> {
    disks: D,
    waits: Waits,
    claimant: Claimant<D>,
    /// The filesystem [`Storage::attach`] gave.
    device: Option<String>,
}

impl SdCard {
    /// Make it before the console lends its card: a reader that was already there is not proven to
    /// be the console's once another console was met.
    pub fn new(owner: Owner) -> Self {
        SdCard::on(SystemDisks, Waits::REAL, owner)
    }
}

impl<D: Disks> SdCard<D> {
    pub fn on(disks: D, waits: Waits, owner: Owner) -> Self {
        SdCard { disks, waits, claimant: Claimant::new(owner, VolumeKind::SdCard), device: None }
    }

    /// Whether the filesystem is a console's card: the one that was attached, one with the console's
    /// label, or one that holds recordings.
    fn is_card(&self, candidate: &Candidate) -> bool {
        candidate.is_card() || self.device.as_ref() == Some(&candidate.device)
    }

    /// The readers that belong to the console. One that is mounted and holds something else is kept
    /// for the explanation, and raises no doubt when nothing tells whose it is.
    fn own(&mut self) -> Result<Vec<Candidate>, Error> {
        let (cards, others): (Vec<_>, Vec<_>) =
            self.disks.candidates()?.into_iter().partition(|c| self.is_card(c));
        let mut own = self.claimant.own(cards, |c| &c.device)?;
        let others = others.into_iter().filter(|c| c.mountpoint.is_some()).collect();
        own.extend(self.claimant.own(others, |c| &c.device).unwrap_or_default());
        Ok(own)
    }

    /// Mounts the card read-only. The desktop may have been faster, which is not a failure.
    fn mount(&mut self, device: &str) -> Result<(), Error> {
        let Err(why) = self.disks.mount_read_only(device) else { return Ok(()) };
        let mounted = self.disks.candidates()?.iter().any(|c| c.device == device && c.mountpoint.is_some());
        if mounted { Ok(()) } else { Err(why) }
    }

    /// What has to be unmounted before the console takes its card back. The card of another console
    /// is left out; one whose console cannot be told is an error, and so is a disk that is mounted,
    /// has the identity of the reader and may be the card without looking like it.
    fn mounted(&mut self) -> Result<Vec<(String, PathBuf)>, Error> {
        let (cards, others): (Vec<_>, Vec<_>) =
            self.disks.candidates()?.into_iter().partition(|c| self.is_card(c));
        let mine = |claimant: &Claimant<D>, found: Vec<Candidate>| in_use(claimant.own(found, |c| &c.device));
        let known = self.device.is_some() || !mine(&self.claimant, cards.clone()).is_ok_and(|c| c.is_empty());
        let mounted = |found: Vec<Candidate>| -> Vec<Candidate> {
            found.into_iter().filter(|c| c.mountpoint.is_some()).collect()
        };
        if !known && let Some(stranger) = mine(&self.claimant, mounted(others))?.pop() {
            return Err(Error::NotRecordingCard(stranger.mountpoint.unwrap_or_default()));
        }
        let own = mine(&self.claimant, mounted(cards))?;
        Ok(own.into_iter().filter_map(|c| Some((c.device, c.mountpoint?))).collect())
    }

    /// Unmounts the card wherever it is mounted and whoever mounted it, until it has stayed
    /// unmounted for `settle`.
    fn unmount(&mut self, settle: Duration) -> Result<(), Error> {
        let mut attempts = 0;
        let mut refused: Option<Error> = None;
        let mut settled = false;
        loop {
            let mounted = self.mounted()?;
            if mounted.is_empty() {
                if settled || !self.disks.reader_present()? {
                    return Ok(());
                }
                settled = true;
                std::thread::sleep(settle);
                continue;
            }
            settled = false;
            if attempts == UNMOUNT_ATTEMPTS {
                return Err(refused.unwrap_or_else(|| {
                    Error::Command("the card is mounted again each time it is unmounted".into())
                }));
            }
            if attempts > 0 {
                std::thread::sleep(self.waits.retry);
            }
            attempts += 1;
            for (device, root) in &mounted {
                self.disks.sync(root);
                refused = self.disks.unmount(device).err();
            }
        }
    }
}

impl<D: Disks> Storage for SdCard<D> {
    fn attach(&mut self, timeout: Duration, cancelled: &dyn Fn() -> bool) -> Result<Volume, Error> {
        let deadline = Instant::now() + timeout;
        let mut first_seen: Option<Instant> = None;
        let mut mount_tried = false;
        let mut reopened = 0;
        let mut refused: Option<PathBuf> = None;
        let mut hesitation = Hesitation::default();
        loop {
            if cancelled() {
                return Err(Error::Cancelled);
            }
            let own = self.own();
            let decision = decide(&hesitation.weigh(own)?);
            if let Some((root, device)) = decision.check.iter().find(|(root, _)| looks_like_card(root)) {
                self.device = Some(device.clone());
                if reopened == REOPEN_ATTEMPTS || !self.disks.mounted_for_writing(device) {
                    return self.claimant.volume(root.clone(), device);
                }
                if reopened > 0 {
                    std::thread::sleep(self.waits.retry);
                }
                reopened += 1;
                self.disks.sync(root);
                if self.disks.unmount(device).is_ok() {
                    mount_tried = true;
                    self.mount(device)?;
                }
                continue;
            }
            if let Some((root, _)) = decision.check.first() {
                refused = Some(root.clone());
            }
            if let Some(device) = &decision.mount {
                let seen = *first_seen.get_or_insert_with(Instant::now);
                if !mount_tried && seen.elapsed() >= self.waits.automount {
                    mount_tried = true;
                    self.mount(device)?;
                }
            }
            if Instant::now() >= deadline {
                return Err(hesitation.or(refused.map_or(Error::CardNotFound, Error::NotRecordingCard)));
            }
            std::thread::sleep(self.waits.poll);
        }
    }

    fn detach(&mut self) -> Result<(), Error> {
        self.unmount(Duration::ZERO)
    }

    fn release(&mut self) -> Result<(), Error> {
        self.unmount(self.waits.settle)
    }

    fn inspect(&mut self) -> Option<Computer> {
        let own = self.own().ok()?;
        let cards: Vec<Candidate> = own.into_iter().filter(|c| self.is_card(c)).collect();
        let [card] = cards.as_slice() else { return None };
        self.disks.facts(&card.device, card.mountpoint.as_deref())
    }

    fn eject(&mut self) -> Result<(), Error> {
        let own = self.own()?;
        let cards: Vec<Candidate> = own.into_iter().filter(|c| self.is_card(c)).collect();
        if cards.is_empty() {
            return Err(Error::CardNotFound);
        }
        if let Err(e) = self.unmount(Duration::ZERO) {
            return Err(match e {
                Error::Command(why) if cardcare::is_busy_message(&why) => {
                    let mut programs = Vec::new();
                    for root in cards.iter().filter_map(|c| c.mountpoint.as_deref()) {
                        programs.extend(self.disks.holders(root));
                    }
                    programs.sort();
                    programs.dedup();
                    Error::Refused(cardcare::busy_text(&programs))
                }
                e => e,
            });
        }
        let mut disks: Vec<String> = cards.iter().filter_map(|c| cardcare::whole_disk(&c.device)).collect();
        disks.sort();
        disks.dedup();
        for disk in &disks {
            self.disks.power_off(disk)?;
        }
        self.device = None;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::discovery::Bus;
    use crate::place::{Census, Doubt};
    use crate::simulator::{SimulatedConsole, SimulatedReader, SimulatedVolume};
    use crate::transport::scripted::ScriptedBus;
    use std::sync::Arc;

    const LSBLK: &str = r#"{"blockdevices":[
      {"name":"nvme0n1","path":"/dev/nvme0n1","type":"disk","tran":"nvme","fstype":null,"label":null,"mountpoint":null,
       "children":[{"name":"nvme0n1p2","path":"/dev/nvme0n1p2","type":"part","tran":null,"fstype":"ext4","label":null,"mountpoint":"/"}]},
      {"name":"sda","path":"/dev/sda","type":"disk","tran":"usb","fstype":null,"label":null,"mountpoint":null,
       "children":[{"name":"sda1","path":"/dev/sda1","type":"part","tran":null,"fstype":"exfat","label":"PHOTOS","mountpoint":"/run/media/u/PHOTOS"}]},
      {"name":"sdb","path":"/dev/sdb","type":"disk","tran":"usb","fstype":null,"label":null,"mountpoint":null,
       "children":[{"name":"sdb1","path":"/dev/sdb1","type":"part","tran":null,"fstype":"exfat","label":"RodeCaster","mountpoint":null}]},
      {"name":"sdc","path":"/dev/sdc","type":"disk","tran":"usb","fstype":null,"label":null,"mountpoint":null,
       "children":[{"name":"sdc1","path":"/dev/sdc1","type":"part","tran":null,"fstype":"vfat","label":"Linux File-Stor","mountpoint":null}]}
    ]}"#;

    fn identity(name: &str) -> Option<(u16, u16)> {
        match name {
            "sdb" | "sda" => Some((READER_VENDOR_ID, READER_PRODUCT_ID)),
            "sdc" => Some((0x19f7, 0x0030)),
            _ => None,
        }
    }

    #[test]
    fn only_disks_with_the_readers_identity_are_candidates() {
        let found = candidates(LSBLK, &identity).expect("parse");
        let devices: Vec<&str> = found.iter().map(|c| c.device.as_str()).collect();
        assert_eq!(devices, ["/dev/sda1", "/dev/sdb1"], "the pad gadget and the system disk are not cards");
        assert!(candidates(LSBLK, &|_| None).expect("parse").is_empty());
        assert!(candidates("not json", &identity).is_err());
    }

    #[test]
    fn an_unmounted_disk_is_only_mounted_when_labelled_like_the_console() {
        let found = candidates(LSBLK, &identity).expect("parse");
        let decision = decide(&found);
        assert_eq!(decision.check, [(PathBuf::from("/run/media/u/PHOTOS"), "/dev/sda1".to_string())]);
        assert_eq!(decision.mount.as_deref(), Some("/dev/sdb1"));
        let other_label =
            vec![Candidate { device: "/dev/sdd1".into(), label: "HOLIDAY".into(), mountpoint: None }];
        assert_eq!(decide(&other_label), Decision::default(), "another label is never mounted");
        assert_eq!(decide(&[]), Decision::default());
    }

    #[test]
    fn the_card_is_recognised_by_its_content() {
        let dir = tempfile::tempdir().expect("temp dir");
        assert!(!looks_like_card(dir.path()));
        std::fs::create_dir(dir.path().join(RECORDINGS_DIR)).expect("folder");
        assert!(looks_like_card(dir.path()));
    }

    #[test]
    fn mounting_is_read_only() {
        let args = SystemDisks::mount_args("/dev/sdz1");
        assert_eq!(args.last().map(String::as_str), Some("ro"));
        assert_eq!(args[args.len() - 2], "-o");
    }

    #[test]
    fn a_mount_is_read_only_when_every_mount_of_the_device_is() {
        let line = |options: &str, device: &str, system: &str| {
            format!(
                "98 30 8:17 / /run/media/u/Rode\\040Caster {options} shared:5 - exfat {device} {system}\n"
            )
        };
        let read_write = line("rw,nosuid,nodev", "/dev/sdb1", "rw,fmask=0022");
        let read_only = line("ro,nosuid,nodev", "/dev/sdb1", "ro,fmask=0022");
        let other = line("rw", "/dev/sda1", "rw");
        assert!(mounted_for_writing(&read_write, "/dev/sdb1"));
        assert!(!mounted_for_writing(&(other.clone() + &read_only), "/dev/sdb1"));
        assert!(mounted_for_writing(&(read_only + &read_write), "/dev/sdb1"));
        assert!(mounted_for_writing(&other, "/dev/sdb1"), "not listed: nothing proves that it is read-only");
    }

    #[test]
    fn a_reader_whose_content_is_not_known_yet_is_seen() {
        let blank =
            r#"{"blockdevices":[{"name":"sdb","path":"/dev/sdb","type":"disk","tran":"usb","fstype":null}]}"#;
        assert!(candidates(blank, &identity).expect("parse").is_empty());
        assert!(reader_present(blank, &identity).expect("parse"));
        assert!(!reader_present(blank, &|_| None).expect("parse"));
    }

    /// A card the console lends, and a desktop that mounts it after `looks` looks at the disks.
    fn lent(looks: Option<usize>) -> (tempfile::TempDir, SimulatedConsole, SimulatedVolume, SimulatedReader) {
        let dir = tempfile::tempdir().expect("temp dir");
        let card = SimulatedVolume::card(dir.path()).expect("card");
        let mut reader = SimulatedReader::new(card.clone());
        if let Some(looks) = looks {
            reader = reader.automount_after(looks);
        }
        let console =
            SimulatedConsole::realistic().with_card(card.clone()).lending(crate::transfer::TRANSFER_SD);
        (dir, console, card, reader)
    }

    /// The only console of a computer.
    fn owner() -> Owner {
        let bus = ScriptedBus::new();
        let console = bus.plug(0x0094, "A", "1-1").console().expect("console");
        Owner::new(Arc::new(bus), Census::default(), console)
    }

    fn sd(reader: &SimulatedReader) -> SdCard<SimulatedReader> {
        SdCard::on(reader.clone(), Waits::NONE, owner())
    }

    const LIMIT: Duration = Duration::from_secs(5);

    #[test]
    fn a_card_the_desktop_mounted_for_writing_is_mounted_again_read_only() {
        let (_dir, _console, card, reader) = lent(Some(0));
        let mut storage = sd(&reader);
        let volume = storage.attach(LIMIT, &|| false).expect("attach");
        assert!(looks_like_card(volume.root().expect("root")));
        assert!(card.is_mounted() && !reader.is_writable());
        assert_eq!((reader.unmounts(), reader.read_only_mounts()), (1, 1));
        storage.release().expect("release");
        assert!(!card.is_mounted());
    }

    #[test]
    fn a_card_nobody_mounted_is_mounted_read_only_once() {
        let (_dir, _console, card, reader) = lent(None);
        sd(&reader).attach(LIMIT, &|| false).expect("attach");
        assert!(card.is_mounted() && !reader.is_writable());
        assert_eq!((reader.unmounts(), reader.read_only_mounts()), (0, 1));
    }

    #[test]
    fn a_card_another_program_uses_is_read_as_it_is_and_not_released() {
        let (_dir, _console, card, reader) = lent(Some(0));
        reader.set_busy(true);
        let mut storage = sd(&reader);
        storage.attach(LIMIT, &|| false).expect("attach");
        assert!(reader.is_writable() && reader.read_only_mounts() == 0);
        assert!(matches!(storage.detach(), Err(Error::Command(why)) if why.contains("busy")));
        assert!(matches!(storage.release(), Err(Error::Command(why)) if why.contains("busy")));
        assert!(card.is_mounted());
        reader.set_busy(false);
        storage.release().expect("release");
        assert!(!card.is_mounted());
    }

    #[test]
    fn a_card_mounted_by_the_desktop_before_the_copy_began_is_released_by_another_storage() {
        let (_dir, console, card, reader) = lent(Some(0));
        assert!(matches!(sd(&reader).attach(LIMIT, &|| true), Err(Error::Cancelled)));
        assert_eq!(reader.clone().candidates().expect("list").len(), 1);
        assert!(card.is_mounted(), "the desktop did it");
        sd(&reader).release().expect("release");
        assert!(!card.is_mounted());
        drop(console.lending(crate::transfer::TRANSFER_OFF));
        assert_eq!(card.ejected_while_mounted(), 0);
    }

    #[test]
    fn a_card_the_desktop_mounts_during_the_release_is_unmounted_too() {
        let (_dir, _console, card, reader) = lent(Some(1));
        sd(&reader).release().expect("release");
        assert!(!card.is_mounted());
        assert_eq!(reader.unmounts(), 1);
    }

    #[test]
    fn releasing_a_card_that_is_not_lent_does_nothing() {
        let dir = tempfile::tempdir().expect("temp dir");
        let reader = SimulatedReader::new(SimulatedVolume::card(dir.path()).expect("card"));
        sd(&reader).release().expect("release");
        assert_eq!(reader.unmounts(), 0);
    }

    /// Disks that are all there is to see, with one mounted somewhere.
    struct Fixed(Vec<Candidate>);

    impl Plugs for Fixed {
        fn present() -> Vec<Identity> {
            Vec::new()
        }

        fn thing(_: &str, _: &[Identity]) -> Thing {
            Thing::default()
        }

        fn mounted(_: &Path) -> Result<Mounted, Error> {
            Ok(Mounted::default())
        }
    }

    impl Disks for Fixed {
        fn candidates(&mut self) -> Result<Vec<Candidate>, Error> {
            Ok(self.0.clone())
        }

        fn reader_present(&mut self) -> Result<bool, Error> {
            Ok(!self.0.is_empty())
        }

        fn mounted_for_writing(&mut self, _: &str) -> bool {
            true
        }

        fn sync(&mut self, _: &Path) {}

        fn mount_read_only(&mut self, _: &str) -> Result<(), Error> {
            Ok(())
        }

        fn unmount(&mut self, device: &str) -> Result<(), Error> {
            self.0.iter_mut().filter(|c| c.device == device).for_each(|c| c.mountpoint = None);
            Ok(())
        }
    }

    #[test]
    fn a_disk_that_may_be_the_card_is_never_taken_for_nothing() {
        let dir = tempfile::tempdir().expect("temp dir");
        let photos = Candidate {
            device: "/dev/sda1".into(),
            label: "PHOTOS".into(),
            mountpoint: Some(dir.path().to_path_buf()),
        };
        let mut alone = SdCard::on(Fixed(vec![photos.clone()]), Waits::NONE, owner());
        assert_eq!(alone.release(), Err(Error::NotRecordingCard(dir.path().to_path_buf())));
        let card = Candidate {
            device: "/dev/sdb1".into(),
            label: CARD_LABEL.into(),
            mountpoint: Some(dir.path().join("card")),
        };
        let mut both = SdCard::on(Fixed(vec![photos.clone(), card]), Waits::NONE, owner());
        both.release().expect("the card is released");
        assert_eq!(both.disks.0[0], photos, "the other disk is left alone");
        assert_eq!(both.disks.0[1].mountpoint, None);
    }

    /// A card that is mounted, a program that may hold it, and the disks that were switched off.
    struct Ejecting {
        disks: Fixed,
        holders: Vec<String>,
        busy: bool,
        off: Vec<String>,
    }

    impl Plugs for Ejecting {
        fn present() -> Vec<Identity> {
            Fixed::present()
        }

        fn thing(device: &str, before: &[Identity]) -> Thing {
            Fixed::thing(device, before)
        }

        fn mounted(root: &Path) -> Result<Mounted, Error> {
            Fixed::mounted(root)
        }
    }

    impl Disks for Ejecting {
        fn candidates(&mut self) -> Result<Vec<Candidate>, Error> {
            self.disks.candidates()
        }

        fn reader_present(&mut self) -> Result<bool, Error> {
            Ok(self.off.is_empty() && self.disks.reader_present()?)
        }

        fn mounted_for_writing(&mut self, _: &str) -> bool {
            false
        }

        fn sync(&mut self, _: &Path) {}

        fn mount_read_only(&mut self, _: &str) -> Result<(), Error> {
            Ok(())
        }

        fn unmount(&mut self, device: &str) -> Result<(), Error> {
            if self.busy {
                return Err(Error::Command(
                    "udisksctl failed: Error unmounting /dev/sdb1: GDBus.Error:org.freedesktop.UDisks2.Error.DeviceBusy: target is busy".into(),
                ));
            }
            self.disks.unmount(device)
        }

        fn holders(&mut self, _: &Path) -> Vec<String> {
            self.holders.clone()
        }

        fn power_off(&mut self, device: &str) -> Result<(), Error> {
            self.off.push(device.to_string());
            Ok(())
        }
    }

    fn mounted_card(busy: bool) -> SdCard<Ejecting> {
        let card = Candidate {
            device: "/dev/sdb1".into(),
            label: CARD_LABEL.into(),
            mountpoint: Some(PathBuf::from("/run/media/u/RodeCaster")),
        };
        let disks = Ejecting { disks: Fixed(vec![card]), holders: vec!["vlc".into()], busy, off: Vec::new() };
        SdCard::on(disks, Waits::NONE, owner())
    }

    #[test]
    fn ejecting_unmounts_the_card_then_switches_its_disk_off() {
        let mut storage = mounted_card(false);
        storage.eject().expect("ejected");
        assert_eq!(storage.disks.disks.0[0].mountpoint, None);
        assert_eq!(storage.disks.off, vec!["/dev/sdb".to_string()]);
    }

    #[test]
    fn a_card_a_program_holds_is_not_switched_off_and_the_program_is_named() {
        let mut storage = mounted_card(true);
        let refused = storage.eject().expect_err("refused");
        assert_eq!(refused, Error::Refused(cardcare::busy_text(&["vlc".to_string()])));
        assert!(storage.disks.off.is_empty());
    }

    #[test]
    fn nothing_is_ejected_when_the_card_is_not_there() {
        let disks = Ejecting { disks: Fixed(Vec::new()), holders: Vec::new(), busy: false, off: Vec::new() };
        let mut storage = SdCard::on(disks, Waits::NONE, owner());
        assert_eq!(storage.eject(), Err(Error::CardNotFound));
        assert!(storage.disks.off.is_empty());
    }

    #[test]
    fn a_card_that_may_belong_to_another_console_is_neither_read_nor_released() {
        let (_dir, _console, card, reader) = lent(Some(0));
        let bus = ScriptedBus::new();
        let console = bus.plug(0x0094, "A", "1-1").console().expect("console");
        bus.plug(0x0050, "B", "1-2");
        let census = Census::default();
        census.note(&bus.scan());
        let mut storage = SdCard::on(reader.clone(), Waits::NONE, Owner::new(Arc::new(bus), census, console));
        let unknown = Error::NotOwned { volume: VolumeKind::SdCard, doubt: Doubt::Unknown };
        let refused = storage.attach(Duration::ZERO, &|| false).err();
        assert_eq!(refused, Some(unknown.clone()));
        assert_eq!(storage.release(), Err(unknown), "the console is not told that its card is free");
        assert!(card.is_mounted());
        assert_eq!(reader.unmounts(), 0);
    }

    #[cfg(unix)]
    #[test]
    fn the_usb_identity_is_read_from_the_parents_of_the_disk() {
        let dir = tempfile::tempdir().expect("temp dir");
        let usb = dir.path().join("devices/pci0/usb1/1-2");
        let block = usb.join("1-2:1.0/host6/target6:0:0/6:0:0:0/block/sdb");
        std::fs::create_dir_all(&block).expect("tree");
        std::fs::write(usb.join("idVendor"), "05e3\n").expect("vendor");
        std::fs::write(usb.join("idProduct"), "0764\n").expect("product");
        std::fs::create_dir_all(dir.path().join("class/block")).expect("class");
        std::os::unix::fs::symlink(&block, dir.path().join("class/block/sdb")).expect("link");
        assert_eq!(usb_identity(dir.path(), "sdb"), Some((READER_VENDOR_ID, READER_PRODUCT_ID)));
        assert_eq!(usb_identity(dir.path(), "sdz"), None);
        assert_eq!(usb_identity(dir.path(), "../sdb"), None);
    }
}
