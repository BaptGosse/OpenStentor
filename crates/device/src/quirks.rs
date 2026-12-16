//! The `usbhid.quirks` kernel parameter, read the way the kernel reads it.
//!
//! The kernel keeps [`PLACES`] entries and no more (`MAX_USBHID_BOOT_QUIRKS` in `hid.h`, read by
//! `param_array` in `kernel/params.c`). It stores the first four of a longer list, then reports an
//! error. Where `usbhid` is built in, the entries after the fourth are simply lost. Where it is a
//! module, the error makes the module fail to load: no USB keyboard, mouse or console works.
//!
//! The parameter is read once, when the driver starts: its file in `/sys` is read-only.

use crate::discovery::{VENDOR_ID, protection_order, usb_id};
use crate::platform;

/// How many entries the kernel takes, all devices together.
pub const PLACES: usize = 4;

/// `HID_QUIRK_ALWAYS_POLL`.
pub const ALWAYS_POLL: u32 = 0x400;

const PARAMETER: &str = "usbhid.quirks=";

/// One `vendor:product:flags` entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    pub vendor: u16,
    pub product: u16,
    pub flags: u32,
}

impl Entry {
    /// Reads an entry like the kernel does: `0x`, in lower case, starts each number.
    pub fn parse(text: &str) -> Option<Entry> {
        let (vendor, rest) = hex(text)?;
        let (product, rest) = hex(rest.strip_prefix(':')?)?;
        let (flags, _) = hex(rest.strip_prefix(':')?)?;
        Some(Entry { vendor: u16::try_from(vendor).ok()?, product: u16::try_from(product).ok()?, flags })
    }

    fn of(product: u16, flags: u32) -> Entry {
        Entry { vendor: VENDOR_ID, product, flags: flags | ALWAYS_POLL }
    }

    /// The same device, whatever the flags.
    fn same_device(&self, other: &Entry) -> bool {
        self.vendor == other.vendor && self.product == other.product
    }
}

impl std::fmt::Display for Entry {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "0x{:04x}:0x{:04x}:0x{:08x}", self.vendor, self.product, self.flags)
    }
}

fn hex(text: &str) -> Option<(u32, &str)> {
    let digits = text.strip_prefix("0x")?;
    let end = digits.find(|c: char| !c.is_ascii_hexdigit()).unwrap_or(digits.len());
    Some((u32::from_str_radix(&digits[..end], 16).ok()?, &digits[end..]))
}

/// The values of every `usbhid.quirks` parameter of a kernel command line, in order.
fn values(cmdline: &str) -> impl Iterator<Item = &str> {
    cmdline
        .split_whitespace()
        .take_while(|word| *word != "--")
        .filter_map(|word| word.trim_matches('"').strip_prefix(PARAMETER))
        .map(|value| value.trim_matches('"'))
}

/// The entries the kernel keeps from a command line. A second parameter is written over the first,
/// place by place, and nothing is kept after the fourth place.
pub fn kept(cmdline: &str) -> String {
    let mut places: [Option<&str>; PLACES] = [None; PLACES];
    for value in values(cmdline) {
        for (place, entry) in places.iter_mut().zip(value.split(',')) {
            *place = Some(entry);
        }
    }
    places.iter().map_while(|p| *p).collect::<Vec<_>>().join(",")
}

/// Flags the kernel applies to a RØDE device, from a list it holds: `(null)` is a free place, and
/// the last of two entries for one device wins.
pub fn flags(list: &str, product_id: u16) -> Option<u32> {
    list.trim()
        .split(',')
        .take(PLACES)
        .take_while(|e| *e != "(null)")
        .filter_map(Entry::parse)
        .filter(|e| e.vendor == VENDOR_ID && e.product == product_id)
        .last()
        .map(|e| e.flags)
}

/// Where a `usbhid.quirks` setting was read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    /// `/proc/cmdline`: what the running kernel was given.
    Running,
    /// `/etc/kernel/cmdline`: given to the kernels installed from now on.
    KernelCmdline,
    /// `/etc/default/grub`.
    GrubDefaults,
}

impl Origin {
    pub fn path(self) -> &'static str {
        match self {
            Origin::Running => "/proc/cmdline",
            Origin::KernelCmdline => "/etc/kernel/cmdline",
            Origin::GrubDefaults => "/etc/default/grub",
        }
    }
}

/// A kernel command line, running or prepared for the next start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BootLine {
    pub origin: Origin,
    pub text: String,
}

impl BootLine {
    pub fn new(origin: Origin, text: impl Into<String>) -> BootLine {
        BootLine { origin, text: text.into() }
    }

    /// Every entry written on the line, kept by the kernel or not.
    pub fn entries(&self) -> Vec<&str> {
        values(&self.text).flat_map(|v| v.split(',')).filter(|e| !e.is_empty()).collect()
    }

    /// The parameter that asks the kernel for what it keeps of this line, and nothing more.
    pub fn kept_parameter(&self) -> String {
        format!("{PARAMETER}{}", kept(&self.text))
    }

    /// Whole parameters as written, to name them in a command that removes them.
    pub fn parameters(&self) -> Vec<String> {
        values(&self.text).map(|v| format!("{PARAMETER}{v}")).collect()
    }

    /// True when the kernel cannot take everything that is written here.
    pub fn is_too_long(&self) -> bool {
        values(&self.text).any(|v| v.split(',').count() > PLACES) || self.entries().len() > PLACES
    }

    /// True when the line names the device, in a place the kernel keeps or not.
    pub fn mentions(&self, product_id: u16) -> bool {
        let mut entries = self.entries().into_iter().filter_map(Entry::parse);
        entries.any(|e| e.vendor == VENDOR_ID && e.product == product_id)
    }

    /// True when the kernel started with this line keeps the console polled.
    pub fn protects(&self, product_id: u16) -> bool {
        flags(&kept(&self.text), product_id).is_some_and(|f| f & ALWAYS_POLL != 0)
    }
}

/// The line of the next start that the kernel cannot take whole. The line of the running kernel only
/// counts when no prepared line sets the parameter: it may have been corrected since.
pub fn too_long(lines: &[BootLine]) -> Option<&BootLine> {
    let prepared = |l: &&BootLine| l.origin != Origin::Running && !l.entries().is_empty();
    if lines.iter().any(|l| prepared(&l)) {
        lines.iter().filter(prepared).find(|l| l.is_too_long())
    } else {
        lines.iter().find(|l| l.is_too_long())
    }
}

/// The command lines this user can read.
pub fn boot_lines() -> Vec<BootLine> {
    if !platform::HAS_BOOT_PROTECTION {
        return Vec::new();
    }
    [Origin::Running, Origin::KernelCmdline, Origin::GrubDefaults]
        .into_iter()
        .filter_map(|origin| {
            let text = std::fs::read_to_string(origin.path()).ok()?;
            let text = if origin == Origin::GrubDefaults { grub_line(&text) } else { text };
            Some(BootLine::new(origin, text.trim()))
        })
        .collect()
}

/// The command line GRUB builds from its defaults file: the common part, then the default part.
fn grub_line(text: &str) -> String {
    let value = |key: &str| {
        text.lines()
            .filter_map(|l| l.trim().strip_prefix(key)?.strip_prefix('='))
            .map(|v| v.trim().trim_matches(['"', '\'']))
            .next_back()
            .unwrap_or_default()
    };
    format!("{} {}", value("GRUB_CMDLINE_LINUX"), value("GRUB_CMDLINE_LINUX_DEFAULT")).trim().to_string()
}

/// The USB ids to protect on this computer, in order of need, for the consoles that are `connected`:
/// their current ids come first. Setting the parameter replaces all of it, so a model that is away
/// keeps its share of the places when the `lines` protect it.
pub fn protect_together(lines: &[BootLine], connected: &[u16]) -> Vec<u16> {
    let mut together = connected.to_vec();
    for list in lines.iter().map(|line| kept(&line.text)) {
        for entry in list.split(',').filter_map(Entry::parse) {
            let Some(known) = usb_id(entry.product).filter(|k| k.mode.is_usual()) else { continue };
            let protects = entry.vendor == VENDOR_ID && entry.flags & ALWAYS_POLL != 0;
            let same_model = |id: &u16| usb_id(*id).is_some_and(|k| k.model == known.model);
            if protects && !together.iter().any(same_model) {
                together.push(entry.product);
            }
        }
    }
    protection_order(&together)
}

/// A `usbhid.quirks` value that fits in the kernel's four places.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Plan {
    /// Entries for the console, the most useful first.
    pub console: Vec<Entry>,
    /// Entries of other devices, kept as they are written.
    pub others: Vec<String>,
    /// Wanted ids that have no place.
    pub left_out: Vec<u16>,
}

impl Plan {
    /// Puts the wanted ids, in order of need, in the places the user's other entries leave free.
    /// Entries of the console written before are replaced, and their other flags are kept.
    pub fn new(lines: &[BootLine], wanted: &[u16]) -> Plan {
        let mut others: Vec<&str> = Vec::new();
        let mut known: Vec<Entry> = Vec::new();
        for text in lines.iter().flat_map(BootLine::entries) {
            match Entry::parse(text) {
                Some(e) if is_console(&e, wanted) => known.push(e),
                Some(e) => {
                    let twin = |o: &&str| Entry::parse(o).is_some_and(|o| o.same_device(&e));
                    if !others.iter().any(twin) {
                        others.push(text);
                    }
                }
                None if !others.contains(&text) => others.push(text),
                None => {}
            }
        }
        let room = PLACES.saturating_sub(others.len()).min(wanted.len());
        let (placed, left_out) = wanted.split_at(room);
        let flags = |id: u16| known.iter().filter(|e| e.product == id).fold(0, |all, e| all | e.flags);
        Plan {
            console: placed.iter().map(|id| Entry::of(*id, flags(*id))).collect(),
            others: others.into_iter().map(str::to_string).collect(),
            left_out: left_out.to_vec(),
        }
    }

    /// True when consoles of several models share the places.
    pub fn is_shared(&self) -> bool {
        let ids = self.console.iter().map(|e| e.product).chain(self.left_out.iter().copied());
        let mut models = ids.map(|id| usb_id(id).map(|k| k.model));
        let first = models.next();
        models.any(|m| Some(m) != first)
    }

    /// False when the entries of other devices take every place.
    pub fn fits(&self) -> bool {
        !self.console.is_empty()
    }

    pub fn value(&self) -> String {
        let console = self.console.iter().map(Entry::to_string);
        console.chain(self.others.iter().cloned()).collect::<Vec<_>>().join(",")
    }

    pub fn parameter(&self) -> String {
        format!("{PARAMETER}{}", self.value())
    }
}

fn is_console(entry: &Entry, wanted: &[u16]) -> bool {
    entry.vendor == VENDOR_ID && (wanted.contains(&entry.product) || usb_id(entry.product).is_some())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::discovery::{protection_ids, protection_order};

    const MOUSE: &str = "0x1234:0x5678:0x00000010";
    const PRO_II: &str =
        "0x19f7:0x0094:0x00000400,0x19f7:0x0037:0x00000400,0x19f7:0x0092:0x00000400,0x19f7:0x0078:0x00000400";
    /// What OpenStentor used to tell people to write: seven entries, sorted.
    const SEVEN: &str = "0x19f7:0x0026:0x00000400,0x19f7:0x0030:0x00000400,0x19f7:0x0037:0x00000400,\
0x19f7:0x0072:0x00000400,0x19f7:0x0078:0x00000400,0x19f7:0x0092:0x00000400,0x19f7:0x0094:0x00000400";

    fn running(value: &str) -> BootLine {
        BootLine::new(Origin::Running, format!("root=/dev/sda1 ro usbhid.quirks={value} quiet"))
    }

    #[test]
    fn the_kernel_keeps_the_first_four_entries() {
        let line = running(SEVEN);
        assert_eq!(
            kept(&line.text),
            "0x19f7:0x0026:0x00000400,0x19f7:0x0030:0x00000400,0x19f7:0x0037:0x00000400,0x19f7:0x0072:0x00000400"
        );
        assert!(line.is_too_long());
        assert!(line.mentions(0x0094) && !line.protects(0x0094), "the seventh entry is lost");
        assert!(line.protects(0x0037));
        assert!(!running(PRO_II).is_too_long());
        assert!(running(PRO_II).protects(0x0094));
    }

    #[test]
    fn a_second_parameter_is_written_over_the_first() {
        let line = BootLine::new(Origin::Running, "usbhid.quirks=a,b,c quiet usbhid.quirks=\"d\"");
        assert_eq!(kept(&line.text), "d,b,c");
        assert_eq!(line.entries(), ["a", "b", "c", "d"], "but the user wanted all of them");
        assert!(!line.is_too_long());
        assert_eq!(line.parameters(), ["usbhid.quirks=a,b,c", "usbhid.quirks=d"]);
        assert!(BootLine::new(Origin::Running, "usbhid.quirks=a,b,c usbhid.quirks=d,e").is_too_long());
        assert_eq!(kept("quiet -- usbhid.quirks=a"), "", "the rest is for init");
        assert_eq!(kept("quiet"), "");
    }

    #[test]
    fn a_line_corrected_since_the_start_is_not_reported() {
        let grub = |value: &str| BootLine::new(Origin::GrubDefaults, format!("usbhid.quirks={value}"));
        let silent = BootLine::new(Origin::KernelCmdline, "quiet");
        assert!(too_long(&[running(SEVEN), silent.clone()]).is_some());
        assert!(too_long(&[running(SEVEN), silent, grub(PRO_II)]).is_none());
        assert_eq!(too_long(&[running(PRO_II), grub(SEVEN)]).map(|l| l.origin), Some(Origin::GrubDefaults));
        assert!(too_long(&[]).is_none());
    }

    #[test]
    fn an_empty_entry_still_takes_a_place() {
        assert_eq!(kept("usbhid.quirks=a,,b,c,d"), "a,,b,c");
        assert!(BootLine::new(Origin::Running, "usbhid.quirks=a,b,c,d,").is_too_long());
    }

    #[test]
    fn entries_are_read_like_the_kernel_reads_them() {
        assert_eq!(
            Entry::parse("0x19f7:0x0094:0x400"),
            Some(Entry { vendor: 0x19f7, product: 0x94, flags: 0x400 })
        );
        assert_eq!(Entry::parse("19f7:0094:0400"), None, "0x is required");
        assert_eq!(Entry::parse("0X19F7:0X0094:0X400"), None, "in lower case");
        assert!(Entry::parse("0x19F7:0x0094:0x400").is_some(), "the digits may be in upper case");
        assert_eq!(Entry::parse("0x19f7:0x0094"), None);
        assert_eq!(Entry::parse("(null)"), None);
        assert_eq!(Entry::parse(""), None);
    }

    #[test]
    fn free_places_and_repeated_devices_are_understood() {
        let list = "0x19f7:0x0094:0x00000400,0x19f7:0x0037:0x00000400,(null),(null)\n";
        assert_eq!(flags(list, 0x0094), Some(0x400));
        assert_eq!(flags(list, 0x0092), None);
        assert_eq!(flags("(null),(null),(null),(null)", 0x0094), None);
        let twice = "0x19f7:0x0094:0x00000400,0x19f7:0x0094:0x00000004";
        assert_eq!(flags(twice, 0x0094), Some(0x4), "the last one wins");
    }

    #[test]
    fn a_plan_never_has_more_than_four_entries_and_starts_with_the_connected_id() {
        for id in [0x0094, 0x0037, 0x0092, 0x0078, 0x0050, 0x0093, 0x0079, 0x0095] {
            for others in 0..6 {
                let value: Vec<String> =
                    (0..others).map(|n| format!("0x1234:0x{n:04x}:0x00000010")).collect();
                let plan = Plan::new(&[running(&value.join(","))], &protection_ids(id));
                assert_eq!(plan.others.len(), others, "the user's entries are all kept");
                assert_eq!(plan.fits(), others < PLACES);
                if others <= PLACES {
                    assert!(plan.value().split(',').count() <= PLACES);
                }
                if plan.fits() {
                    assert_eq!(plan.console[0].product, id);
                }
            }
        }
    }

    #[test]
    fn the_plan_of_a_pro_ii_is_its_four_normal_modes() {
        let plan = Plan::new(&[], &protection_ids(0x0094));
        assert_eq!(plan.value(), PRO_II);
        assert!(plan.left_out.is_empty());
        assert_eq!(Plan::new(&[running(SEVEN)], &protection_ids(0x0094)).value(), PRO_II, "the old advice");
        assert_eq!(Plan::new(&[running(PRO_II)], &protection_ids(0x0094)).value(), PRO_II);
    }

    #[test]
    fn the_second_port_and_the_update_mode_come_last() {
        let plan = Plan::new(&[], &protection_ids(0x0026));
        assert_eq!(plan.left_out, [0x0026]);
        assert!(!plan.value().contains("0x0026"));
        assert_eq!(Plan::new(&[], &protection_ids(0x0030)).left_out, [0x0030]);
        let legacy = Plan::new(&[], &protection_ids(0x0072));
        assert_eq!(legacy.console[0].product, 0x0072, "an old firmware is used in that mode");
        assert_eq!(legacy.left_out, [0x0094]);
    }

    #[test]
    fn other_entries_take_the_place_of_the_least_useful_modes() {
        let plan = Plan::new(&[running(&format!("{MOUSE},{SEVEN}"))], &protection_ids(0x0094));
        assert_eq!(
            plan.value(),
            format!("0x19f7:0x0094:0x00000400,0x19f7:0x0037:0x00000400,0x19f7:0x0092:0x00000400,{MOUSE}")
        );
        assert_eq!(plan.left_out, [0x0078]);
    }

    #[test]
    fn other_flags_of_the_console_are_kept() {
        let plan = Plan::new(&[running("0x19f7:0x0094:0x00000004")], &protection_ids(0x0094));
        assert!(plan.value().starts_with("0x19f7:0x0094:0x00000404,"));
    }

    #[test]
    fn several_sources_are_merged_without_repeats() {
        let grub = BootLine::new(Origin::GrubDefaults, format!("quiet usbhid.quirks={MOUSE}"));
        let plan = Plan::new(&[running(MOUSE), grub], &protection_ids(0x0094));
        assert_eq!(plan.others, [MOUSE]);
    }

    #[test]
    fn two_consoles_share_the_places_connected_ids_first() {
        assert_eq!(protection_order(&[0x0094, 0x0095])[..4], [0x0094, 0x0095, 0x0037, 0x0050]);
        let plan = Plan::new(&[], &protection_order(&[0x0037, 0x0050]));
        let ids: Vec<u16> = plan.console.iter().map(|e| e.product).collect();
        assert_eq!(ids, [0x0037, 0x0050, 0x0092, 0x0093]);
        assert!(plan.is_shared() && !Plan::new(&[], &protection_ids(0x0026)).is_shared());
    }

    #[test]
    fn a_model_that_is_away_keeps_its_share_of_the_places() {
        let ids = |line: &str, connected: &[u16]| {
            let lines = [running(line)];
            let plan = Plan::new(&lines, &protect_together(&lines, connected));
            plan.console.iter().map(|e| e.product).collect::<Vec<_>>()
        };
        let both = ids("", &[0x0094, 0x0095]);
        assert_eq!(both, [0x0094, 0x0095, 0x0037, 0x0050]);
        assert_eq!(ids(PRO_II, &[0x0095]), [0x0095, 0x0094, 0x0050, 0x0037], "the Pro II is away");
        assert_eq!(ids(PRO_II, &[0x0092]), [0x0092, 0x0037, 0x0078, 0x0094], "one console, in another mode");
        assert_eq!(ids("0x19f7:0x0095:0x00000004", &[0x0094]), ids("", &[0x0094]), "it was not protected");
        let written = Plan::new(&[], &protect_together(&[], &[0x0094, 0x0095])).value();
        for alone in [0x0094, 0x0095] {
            let mut kept = ids(&written, &[alone]);
            kept.sort_unstable();
            assert_eq!(kept, [0x0037, 0x0050, 0x0094, 0x0095], "advice for one gives what both need");
        }
        let every: Vec<String> = crate::discovery::known_product_ids()
            .into_iter()
            .map(|id| Entry::of(id, 0).to_string())
            .collect();
        assert_eq!(
            ids(&every.join(","), &[0x0094]),
            ids("", &[0x0094]),
            "the list of old versions names a Duo"
        );
    }

    #[test]
    fn grub_defaults_are_joined_like_grub_does() {
        let text = "GRUB_TIMEOUT=5\nGRUB_CMDLINE_LINUX=\"rhgb usbhid.quirks=a,b\"\n\
                    #GRUB_CMDLINE_LINUX_DEFAULT=\"no\"\nGRUB_CMDLINE_LINUX_DEFAULT='quiet'\n";
        assert_eq!(grub_line(text), "rhgb usbhid.quirks=a,b quiet");
        assert_eq!(grub_line(""), "");
    }

    /// The helper script works out the same values as the application.
    #[cfg(unix)]
    #[test]
    fn the_helper_script_gives_the_same_value() {
        let script = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../packaging/linux/openstentor-protect");
        let shared = format!("{MOUSE},0x19f7:0x0095:0x00000400,0x19f7:0x0094:0x00000400");
        let cases: [(&str, &[u16]); 15] = [
            ("", &[0x0094]),
            ("", &[0x0050]),
            (SEVEN, &[0x0094]),
            (PRO_II, &[0x0037]),
            (MOUSE, &[0x0095]),
            ("0x19f7:0x0094:0x00000004", &[0x0094]),
            ("0x1:0x1:0x4,0x1:0x2:0x4,0x1:0x3:0x4", &[0x0092]),
            ("", &[0x0026]),
            ("", &[0x0abc]),
            ("", &[0x0094, 0x0095]),
            (PRO_II, &[0x0095]),
            (SEVEN, &[0x0050]),
            ("0x19f7:0x0094:0x00000004", &[0x0095]),
            (&shared, &[0x0037]),
            (PRO_II, &[0x0abc, 0x0093]),
        ];
        for (value, ids) in cases {
            let out = std::process::Command::new("sh")
                .arg(&script)
                .args(["compute", value])
                .args(ids.iter().map(|id| format!("{id:04x}")))
                .output()
                .expect("sh");
            let lines = [running(value)];
            let ours = Plan::new(&lines, &protect_together(&lines, ids)).value();
            assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), ours, "{value} {ids:04x?}");
        }
    }
}
