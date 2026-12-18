//! Looking after the console's SD card while this computer has it: what can be read of it without
//! writing anything, a short health line, and what the systems answer when the card is ejected.
//!
//! Nothing here writes to the card. The boot sector is only read, and only when no program has the
//! card mounted for writing: Linux marks a volume dirty while it is mounted for writing, so the flag
//! would say nothing then.

use std::collections::BTreeSet;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

use openstentor_i18n::tr;

use crate::recordings::VolumeState;
use crate::transfer::size_text;

/// What this computer reads of the card it was lent. Every field is `None` when it could not be read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Computer {
    /// Lower case name given by the system: `exfat`, `vfat`, `msdos`…
    pub filesystem: Option<String>,
    /// Size of the file system's partition, in bytes.
    pub size: Option<u64>,
    /// The lock switch of the card is on.
    pub write_protected: Option<bool>,
    /// The file system was not closed properly the last time.
    pub dirty: Option<bool>,
    /// The file system records errors, or a failing medium.
    pub failing: Option<bool>,
}

/// How serious a health line is: the codes of `RecWarning.kind` of the Recordings page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Healthy = 0,
    Warning = 1,
    Problem = 2,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Health {
    pub level: Level,
    pub text: String,
}

/// The size of the card as the computer sees it and as the console says it may differ by this much
/// (percent) before it is worth a warning: a file system is a little smaller than its partition.
const SIZE_TOLERANCE_PERCENT: u64 = 15;

/// A card with less than this share free (percent) is told to be almost full.
const ALMOST_FULL_PERCENT: u64 = 5;

/// The file system as a person writes it.
pub fn filesystem_name(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "exfat" => "exFAT".into(),
        "vfat" | "fat" | "msdos" | "fat32" => "FAT".into(),
        "fat16" => "FAT16".into(),
        "ntfs" => "NTFS".into(),
        "" => String::new(),
        other => other.to_string(),
    }
}

fn differ(computer: u64, console: u64) -> bool {
    let (low, high) = (computer.min(console), computer.max(console));
    high > 0 && (high - low).saturating_mul(100) / high > SIZE_TOLERANCE_PERCENT
}

/// The health line of the card from what the console reports and what this computer read, when it
/// has the card. `None` when there is no card or the console gave no size.
pub fn health(card: &VolumeState, computer: Option<&Computer>) -> Option<Health> {
    if card.inserted != Some(true) {
        return None;
    }
    let (capacity, free) = (card.capacity?, card.free?);
    let lent = card.mounted == Some(false);
    let filesystem =
        computer.and_then(|c| c.filesystem.as_deref()).map(filesystem_name).filter(|f| !f.is_empty());
    let summary = match &filesystem {
        Some(filesystem) => tr!(
            "Card: {free} free of {total}, {filesystem}",
            free = size_text(free),
            total = size_text(capacity),
            filesystem = filesystem
        ),
        None => tr!("Card: {free} free of {total}", free = size_text(free), total = size_text(capacity)),
    };
    let said = |level: Level, advice: String| {
        Some(Health { level, text: tr!("{card}. {advice}", card = summary, advice = advice) })
    };
    if !lent && card.mounted == Some(true) && card.formatted == Some(false) {
        return said(
            Level::Problem,
            tr!(
                "The console cannot read the card's file system. Copy what matters away if you can, then format it on the console."
            ),
        );
    }
    if let Some(c) = computer {
        if c.dirty == Some(true) {
            return said(Level::Problem, tr!("The card was not ejected properly. Let the console check it."));
        }
        if c.failing == Some(true) {
            return said(
                Level::Problem,
                tr!("The card reports errors. Copy the recordings away, then let the console check it."),
            );
        }
        if c.write_protected == Some(true) {
            return said(
                Level::Warning,
                tr!(
                    "The card is write-protected. Slide its lock switch, or the console cannot record on it."
                ),
            );
        }
        if let Some(size) = c.size.filter(|s| differ(*s, capacity)) {
            return said(
                Level::Warning,
                tr!(
                    "This computer sees {computer} but the console says {console}. Let the console check the card.",
                    computer = size_text(size),
                    console = size_text(capacity)
                ),
            );
        }
    }
    if capacity > 0 && free.saturating_mul(100) / capacity < ALMOST_FULL_PERCENT {
        return said(
            Level::Warning,
            tr!("The card is almost full. Copy recordings away, then free it on the console."),
        );
    }
    let text = if computer.is_some() {
        tr!("{card}, healthy", card = summary)
    } else {
        tr!("{card}, no problem reported", card = summary)
    };
    Some(Health { level: Level::Healthy, text })
}

fn le16(sector: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes([*sector.get(at)?, *sector.get(at + 1)?]))
}

/// The flags of a FAT or exFAT boot sector: `(dirty, failing)`. `None` for any other content.
///
/// FAT keeps them in the byte after the boot signature fields (offset 37 for FAT12 and FAT16, 65 for
/// FAT32): bit 0 is "not closed properly", bit 1 "a read or write error happened". exFAT keeps
/// `VolumeFlags` at offset 106: bit 1 is "not closed properly", bit 2 "the medium failed".
pub fn boot_sector_flags(sector: &[u8]) -> Option<(bool, bool)> {
    if sector.len() < 512 || sector.get(510..512) != Some(&[0x55, 0xAA]) {
        return None;
    }
    if sector.get(3..11) == Some(b"EXFAT   ") {
        let flags = le16(sector, 106)?;
        return Some((flags & 0x0002 != 0, flags & 0x0004 != 0));
    }
    let byte = if sector.get(82..87) == Some(b"FAT32") {
        *sector.get(65)?
    } else if sector.get(54..57) == Some(b"FAT") {
        *sector.get(37)?
    } else {
        return None;
    };
    Some((byte & 0x01 != 0, byte & 0x02 != 0))
}

/// Reads the first sector of `device` without opening it for writing. `None` when the system does
/// not let this user read it, which is the usual case without membership of the disk group.
pub fn read_boot_sector(device: &Path) -> Option<Vec<u8>> {
    let mut sector = vec![0u8; 512];
    File::open(device).ok()?.read_exact(&mut sector).ok()?;
    Some(sector)
}

fn json_number(value: Option<&serde_json::Value>) -> Option<u64> {
    let value = value?;
    value.as_u64().or_else(|| value.as_str()?.trim().parse().ok())
}

fn json_flag(value: Option<&serde_json::Value>) -> Option<bool> {
    let value = value?;
    value.as_bool().or_else(|| match value.as_str()?.trim() {
        "1" | "true" => Some(true),
        "0" | "false" => Some(false),
        _ => None,
    })
}

/// What `lsblk -b -J -o PATH,FSTYPE,SIZE,RO,MOUNTPOINT` says of `device`: the file system, the size
/// and whether the disk is read-only, as `(facts, mounted)`.
pub fn computer_from_lsblk(lsblk_json: &str, device: &str) -> Option<(Computer, bool)> {
    fn find<'a>(nodes: &'a [serde_json::Value], device: &str) -> Option<&'a serde_json::Value> {
        for node in nodes {
            if node.get("path").and_then(serde_json::Value::as_str) == Some(device) {
                return Some(node);
            }
            let children = node.get("children").and_then(serde_json::Value::as_array);
            if let Some(found) = children.and_then(|c| find(c, device)) {
                return Some(found);
            }
        }
        None
    }
    let json: serde_json::Value = serde_json::from_str(lsblk_json).ok()?;
    let node = find(json.get("blockdevices")?.as_array()?, device)?;
    let filesystem = node.get("fstype").and_then(serde_json::Value::as_str).map(str::to_string);
    let mounted = node.get("mountpoint").and_then(serde_json::Value::as_str).is_some_and(|m| !m.is_empty());
    let facts = Computer {
        filesystem: filesystem.filter(|f| !f.is_empty()),
        size: json_number(node.get("size")),
        write_protected: json_flag(node.get("ro")),
        dirty: None,
        failing: None,
    };
    Some((facts, mounted))
}

/// Adds what the boot sector says when `sector` is one.
pub fn with_boot_sector(mut facts: Computer, sector: Option<&[u8]>) -> Computer {
    if let Some((dirty, failing)) = sector.and_then(boot_sector_flags) {
        facts.dirty = Some(dirty);
        facts.failing = Some(failing);
    }
    facts
}

/// The whole disk that holds a partition: `/dev/sdb1` is on `/dev/sdb`, `/dev/mmcblk0p1` on
/// `/dev/mmcblk0`, `disk4s1` on `disk4`. A name that is already a whole disk comes back as it is.
/// `None` for a name that follows none of these schemes.
pub fn whole_disk(device: &str) -> Option<String> {
    let cut = device.rfind('/').map_or(0, |i| i + 1);
    let (dir, name) = device.split_at(cut);
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let whole = if let Some(rest) = ["sd", "vd", "hd"].iter().find_map(|p| name.strip_prefix(p)) {
        let letters = rest.trim_end_matches(|c: char| c.is_ascii_digit());
        if letters.is_empty() || !letters.bytes().all(|b| b.is_ascii_lowercase()) {
            return None;
        }
        format!("{}{letters}", &name[..2])
    } else if name.starts_with("mmcblk") || name.starts_with("nvme") {
        match name.rfind('p') {
            Some(i) if i > 0 && name.as_bytes()[i - 1].is_ascii_digit() && digits(&name[i + 1..]) => {
                name[..i].to_string()
            }
            _ => name.to_string(),
        }
    } else if let Some(rest) = name.strip_prefix("disk") {
        match rest.split_once('s') {
            Some((n, p)) if digits(n) && digits(p) => format!("disk{n}"),
            None if digits(rest) => name.to_string(),
            _ => return None,
        }
    } else {
        return None;
    };
    Some(format!("{dir}{whole}"))
}

/// Whether what `udisksctl` said when it refused to unmount means that a program uses the card.
pub fn is_busy_message(message: &str) -> bool {
    let lower = message.to_ascii_lowercase();
    lower.contains("devicebusy") || lower.contains("target is busy") || lower.contains("is busy")
}

/// The program `diskutil` names as the one that refused to let go of a volume, from
/// `... failed to unmount: dissented by PID 412 (/System/Library/CoreServices/Finder.app/Contents/MacOS/Finder)`.
pub fn diskutil_dissent(message: &str) -> Option<String> {
    let after = message.split("dissented by PID").nth(1)?;
    let inside = after.split_once('(')?.1.split_once(')')?.0.trim();
    let program = inside.rsplit('/').next().unwrap_or(inside).trim();
    (!program.is_empty()).then(|| program.to_string())
}

/// What to tell the user when the system keeps the card because programs use it.
pub fn busy_text(programs: &[String]) -> String {
    if programs.is_empty() {
        tr!("The card is still in use by a program on this computer. Close it, then eject again.")
    } else {
        tr!(
            "The card is still in use by {programs}. Close it, then eject again.",
            programs = programs.join(", ")
        )
    }
}

/// The names of the programs among `processes` that have something under `root` open or as their
/// working folder. Each process is its name and the paths it holds.
pub fn names_holding(root: &Path, processes: &[(String, Vec<PathBuf>)]) -> Vec<String> {
    let names: BTreeSet<String> = processes
        .iter()
        .filter(|(_, held)| held.iter().any(|p| p.starts_with(root)))
        .map(|(name, _)| name.clone())
        .collect();
    names.into_iter().collect()
}

/// The programs of this computer, other than this one, that hold something under `root`, read from
/// `/proc`. Empty where there is no `/proc`.
pub fn holders_of(root: &Path) -> Vec<String> {
    let me = std::process::id().to_string();
    let Ok(procs) = std::fs::read_dir("/proc") else { return Vec::new() };
    let mut found = Vec::new();
    for entry in procs.flatten() {
        let pid = entry.file_name().to_string_lossy().into_owned();
        if pid == me || !pid.bytes().all(|b| b.is_ascii_digit()) {
            continue;
        }
        let mut held: Vec<PathBuf> = std::fs::read_link(entry.path().join("cwd")).into_iter().collect();
        if let Ok(fds) = std::fs::read_dir(entry.path().join("fd")) {
            held.extend(fds.flatten().filter_map(|fd| std::fs::read_link(fd.path()).ok()));
        }
        if held.iter().any(|p| p.starts_with(root))
            && let Ok(name) = std::fs::read_to_string(entry.path().join("comm"))
        {
            found.push((name.trim().to_string(), held));
        }
    }
    names_holding(root, &found)
}

#[cfg(test)]
mod tests {
    use super::*;

    const GB: u64 = 1_073_741_824;

    fn card(capacity: u64, free: u64) -> VolumeState {
        VolumeState {
            capacity: Some(capacity),
            free: Some(free),
            inserted: Some(true),
            mounted: Some(true),
            formatted: Some(true),
        }
    }

    fn lent(capacity: u64, free: u64) -> VolumeState {
        VolumeState { mounted: Some(false), formatted: Some(false), ..card(capacity, free) }
    }

    fn exfat() -> Computer {
        Computer {
            filesystem: Some("exfat".into()),
            size: Some(64 * GB),
            write_protected: Some(false),
            dirty: Some(false),
            failing: Some(false),
        }
    }

    #[test]
    fn a_healthy_card_is_told_with_its_file_system() {
        let h = health(&lent(64 * GB, 58 * GB), Some(&exfat())).expect("a line");
        assert_eq!(h.level, Level::Healthy);
        assert_eq!(h.text, "Card: 58.0 GB free of 64.0 GB, exFAT, healthy");
    }

    #[test]
    fn what_only_the_console_says_is_not_called_healthy() {
        let h = health(&card(64 * GB, 58 * GB), None).expect("a line");
        assert_eq!(h.text, "Card: 58.0 GB free of 64.0 GB, no problem reported");
    }

    #[test]
    fn no_card_or_no_size_gives_no_line() {
        let out = VolumeState { inserted: Some(false), ..card(64 * GB, GB) };
        assert_eq!(health(&out, None), None);
        assert_eq!(health(&VolumeState::default(), None), None);
    }

    #[test]
    fn a_card_that_was_not_ejected_properly_says_what_to_do() {
        let dirty = Computer { dirty: Some(true), ..exfat() };
        let h = health(&lent(64 * GB, 58 * GB), Some(&dirty)).expect("a line");
        assert_eq!(h.level, Level::Problem);
        assert!(h.text.ends_with("The card was not ejected properly. Let the console check it."));
    }

    #[test]
    fn errors_a_lock_switch_and_a_wrong_size_are_each_told() {
        let line = |c: Computer| health(&lent(64 * GB, 58 * GB), Some(&c)).expect("a line");
        let failing = line(Computer { failing: Some(true), ..exfat() });
        assert_eq!(failing.level, Level::Problem);
        assert!(failing.text.contains("reports errors"));
        let locked = line(Computer { write_protected: Some(true), ..exfat() });
        assert_eq!(locked.level, Level::Warning);
        assert!(locked.text.contains("lock switch"));
        let small = line(Computer { size: Some(32 * GB), ..exfat() });
        assert_eq!(small.level, Level::Warning);
        assert!(small.text.contains("sees 32.0 GB but the console says 64.0 GB"));
        let close = line(Computer { size: Some(63 * GB), ..exfat() });
        assert_eq!(close.level, Level::Healthy, "a file system is a little smaller than its partition");
    }

    #[test]
    fn a_card_the_console_cannot_read_is_a_problem_but_a_lent_one_is_not() {
        let unreadable = VolumeState { formatted: Some(false), ..card(64 * GB, 64 * GB) };
        let h = health(&unreadable, None).expect("a line");
        assert_eq!(h.level, Level::Problem);
        assert!(h.text.contains("format it on the console"));
        assert_eq!(health(&lent(64 * GB, 64 * GB), None).expect("a line").level, Level::Healthy);
    }

    #[test]
    fn a_card_that_is_nearly_full_is_a_warning() {
        let h = health(&card(64 * GB, GB), None).expect("a line");
        assert_eq!(h.level, Level::Warning);
        assert!(h.text.contains("almost full"));
    }

    #[test]
    fn file_systems_are_named_as_people_write_them() {
        assert_eq!(filesystem_name("exfat"), "exFAT");
        assert_eq!(filesystem_name("vfat"), "FAT");
        assert_eq!(filesystem_name("ext4"), "ext4");
        assert_eq!(filesystem_name(""), "");
    }

    fn sector(layout: &str, flags: u8) -> Vec<u8> {
        let mut s = vec![0u8; 512];
        s[510] = 0x55;
        s[511] = 0xAA;
        match layout {
            "fat32" => {
                s[82..90].copy_from_slice(b"FAT32   ");
                s[65] = flags;
            }
            "fat16" => {
                s[54..62].copy_from_slice(b"FAT16   ");
                s[37] = flags;
            }
            _ => {
                s[3..11].copy_from_slice(b"EXFAT   ");
                s[106] = flags;
            }
        }
        s
    }

    #[test]
    fn the_flags_of_each_file_system_are_read_where_it_keeps_them() {
        assert_eq!(boot_sector_flags(&sector("fat32", 0)), Some((false, false)));
        assert_eq!(boot_sector_flags(&sector("fat32", 1)), Some((true, false)));
        assert_eq!(boot_sector_flags(&sector("fat16", 3)), Some((true, true)));
        assert_eq!(boot_sector_flags(&sector("exfat", 0)), Some((false, false)));
        assert_eq!(boot_sector_flags(&sector("exfat", 2)), Some((true, false)));
        assert_eq!(boot_sector_flags(&sector("exfat", 6)), Some((true, true)));
    }

    #[test]
    fn a_sector_that_is_not_a_boot_sector_says_nothing() {
        assert_eq!(boot_sector_flags(&[0u8; 512]), None);
        assert_eq!(boot_sector_flags(&[0x55, 0xAA]), None);
        let mut other = vec![0u8; 512];
        other[510] = 0x55;
        other[511] = 0xAA;
        assert_eq!(boot_sector_flags(&other), None);
    }

    #[test]
    fn the_facts_of_a_disk_come_from_lsblk_in_both_of_its_styles() {
        let new = r#"{"blockdevices":[{"path":"/dev/sdb","fstype":null,"size":63864569856,"ro":false,"mountpoint":null,
            "children":[{"path":"/dev/sdb1","fstype":"exfat","size":63863521280,"ro":true,"mountpoint":"/run/media/u/RodeCaster"}]}]}"#;
        let (facts, mounted) = computer_from_lsblk(new, "/dev/sdb1").expect("found");
        assert_eq!(facts.filesystem.as_deref(), Some("exfat"));
        assert_eq!(facts.size, Some(63_863_521_280));
        assert_eq!(facts.write_protected, Some(true));
        assert!(mounted);
        let old = r#"{"blockdevices":[{"path":"/dev/sdb1","fstype":"exfat","size":"63863521280","ro":"0","mountpoint":null}]}"#;
        let (facts, mounted) = computer_from_lsblk(old, "/dev/sdb1").expect("found");
        assert_eq!((facts.size, facts.write_protected, mounted), (Some(63_863_521_280), Some(false), false));
        assert_eq!(computer_from_lsblk(old, "/dev/sdc1"), None);
        assert_eq!(computer_from_lsblk("not json", "/dev/sdb1"), None);
    }

    #[test]
    fn the_boot_sector_adds_what_lsblk_cannot_say() {
        let base = Computer { filesystem: Some("exfat".into()), ..Computer::default() };
        let with = with_boot_sector(base.clone(), Some(&sector("exfat", 2)));
        assert_eq!((with.dirty, with.failing), (Some(true), Some(false)));
        assert_eq!(with_boot_sector(base.clone(), None), base);
    }

    #[test]
    fn a_partition_is_found_on_its_whole_disk() {
        assert_eq!(whole_disk("/dev/sdb1").as_deref(), Some("/dev/sdb"));
        assert_eq!(whole_disk("/dev/sdb").as_deref(), Some("/dev/sdb"));
        assert_eq!(whole_disk("/dev/sdaa12").as_deref(), Some("/dev/sdaa"));
        assert_eq!(whole_disk("/dev/mmcblk0p1").as_deref(), Some("/dev/mmcblk0"));
        assert_eq!(whole_disk("/dev/mmcblk0").as_deref(), Some("/dev/mmcblk0"));
        assert_eq!(whole_disk("disk4s1").as_deref(), Some("disk4"));
        assert_eq!(whole_disk("disk4").as_deref(), Some("disk4"));
        assert_eq!(whole_disk("/dev/loop0"), None);
        assert_eq!(whole_disk("/dev/sd"), None);
        assert_eq!(whole_disk("E:"), None);
    }

    #[test]
    fn what_udisks_says_when_the_card_is_busy_is_recognised() {
        let busy = "udisksctl failed: Error unmounting /dev/sdb1: GDBus.Error:org.freedesktop.UDisks2.Error.DeviceBusy: target is busy";
        assert!(is_busy_message(busy));
        assert!(!is_busy_message("udisksctl failed: Error unmounting /dev/sdb1: Not authorized"));
    }

    #[test]
    fn the_program_diskutil_names_is_the_one_that_holds_the_card() {
        let said = "Volume RodeCaster on disk4s1 failed to unmount: dissented by PID 412 (/System/Library/CoreServices/Finder.app/Contents/MacOS/Finder)";
        assert_eq!(diskutil_dissent(said).as_deref(), Some("Finder"));
        assert_eq!(diskutil_dissent("Unmount failed"), None);
    }

    #[test]
    fn busy_is_told_plainly_with_or_without_names() {
        assert_eq!(
            busy_text(&["vlc".into(), "nautilus".into()]),
            "The card is still in use by vlc, nautilus. Close it, then eject again."
        );
        assert!(busy_text(&[]).contains("a program on this computer"));
    }

    #[test]
    fn programs_that_hold_something_on_the_card_are_named_once() {
        let root = Path::new("/run/media/u/RodeCaster");
        let procs = vec![
            ("vlc".to_string(), vec![root.join("RODECaster/1/a.wav")]),
            ("vlc".to_string(), vec![PathBuf::from("/home/u")]),
            ("bash".to_string(), vec![root.to_path_buf()]),
            ("firefox".to_string(), vec![PathBuf::from("/run/media/u/RodeCaster2/x")]),
        ];
        assert_eq!(names_holding(root, &procs), vec!["bash".to_string(), "vlc".to_string()]);
    }
}
