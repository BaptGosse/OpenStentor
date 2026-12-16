//! The console's SD card as it appears on this computer in transfer mode 1.
//!
//! The card is not the console's pad gadget: it is a separate USB card reader (Genesys Logic
//! `05e3:0764`) holding an exFAT volume labelled `RodeCaster` with the recordings in
//! `RODECaster/<n> - <date>/`. Because that identity is shared by plain card readers, a disk is
//! only used when it has the reader's USB identity **and** a `RODECaster` folder. A disk with the
//! identity but another label is never mounted; one that is mounted and has no such folder is
//! refused. No other disk of the computer is looked at.
//!
//! Nothing here writes: a volume mounted by this module is mounted read-only.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::transfer::{Error, Storage, find_program};

pub const READER_VENDOR_ID: u16 = 0x05e3;
pub const READER_PRODUCT_ID: u16 = 0x0764;
/// Folder at the root of the card that holds the recordings.
pub const RECORDINGS_DIR: &str = "RODECaster";
/// Label the console gives the card.
pub const CARD_LABEL: &str = "RodeCaster";

const FILE_SYSTEMS: [&str; 2] = ["exfat", "vfat"];
const POLL: Duration = Duration::from_millis(250);
const AUTOMOUNT_GRACE: Duration = Duration::from_secs(3);
const UNMOUNT_ATTEMPTS: u32 = 5;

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

fn run(program: &str, args: &[&str]) -> Result<String, Error> {
    let tool = find_program(program).ok_or(Error::MissingTool {
        tool: if program == "lsblk" { "lsblk" } else { "udisksctl" },
        why: "it is needed to reach the console's SD card (packages util-linux and udisks2)",
    })?;
    let output = Command::new(tool)
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| Error::Command(format!("cannot run {program}: {e}")))?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        let err = String::from_utf8_lossy(&output.stderr);
        Err(Error::Command(format!("{program} failed: {}", err.trim())))
    }
}

fn list_candidates() -> Result<Vec<Candidate>, Error> {
    let json = run("lsblk", &["-J", "-o", "NAME,PATH,TYPE,TRAN,FSTYPE,LABEL,MOUNTPOINT"])?;
    candidates(&json, &|name| usb_identity(Path::new("/sys"), name))
}

/// The SD card reached through `lsblk` and `udisksctl`, read only.
#[derive(Debug, Default)]
pub struct SdCard {
    device: Option<String>,
}

impl SdCard {
    pub fn new() -> Self {
        SdCard::default()
    }

    /// `udisksctl` arguments that mount `device` read-only.
    pub fn mount_args(device: &str) -> Vec<String> {
        ["mount", "--no-user-interaction", "-b", device, "-o", "ro"].iter().map(|s| s.to_string()).collect()
    }
}

impl Storage for SdCard {
    fn attach(&mut self, timeout: Duration, cancelled: &dyn Fn() -> bool) -> Result<PathBuf, Error> {
        let deadline = Instant::now() + timeout;
        let mut first_seen: Option<Instant> = None;
        let mut mount_tried = false;
        let mut refused: Option<PathBuf> = None;
        loop {
            if cancelled() {
                return Err(Error::Cancelled);
            }
            let decision = decide(&list_candidates()?);
            if let Some((root, device)) = decision.check.iter().find(|(root, _)| looks_like_card(root)) {
                self.device = Some(device.clone());
                return Ok(root.clone());
            }
            if let Some((root, _)) = decision.check.first() {
                refused = Some(root.clone());
            }
            if let Some(device) = &decision.mount {
                let seen = *first_seen.get_or_insert_with(Instant::now);
                if !mount_tried && seen.elapsed() >= AUTOMOUNT_GRACE {
                    mount_tried = true;
                    let args = SdCard::mount_args(device);
                    let args: Vec<&str> = args.iter().map(String::as_str).collect();
                    run("udisksctl", &args)?;
                }
            }
            if Instant::now() >= deadline {
                return Err(refused.map_or(Error::CardNotFound, Error::NotRecordingCard));
            }
            std::thread::sleep(POLL);
        }
    }

    fn detach(&mut self) -> Result<(), Error> {
        let Some(device) = self.device.take() else { return Ok(()) };
        let mut last = Ok(());
        for attempt in 0..UNMOUNT_ATTEMPTS {
            if !list_candidates()?.iter().any(|c| c.device == device && c.mountpoint.is_some()) {
                return Ok(());
            }
            if attempt > 0 {
                std::thread::sleep(Duration::from_secs(1));
            }
            last = run("udisksctl", &["unmount", "--no-user-interaction", "-b", &device]).map(|_| ());
            if last.is_ok() {
                return Ok(());
            }
        }
        last
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let args = SdCard::mount_args("/dev/sdz1");
        assert_eq!(args.last().map(String::as_str), Some("ro"));
        assert_eq!(args[args.len() - 2], "-o");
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
