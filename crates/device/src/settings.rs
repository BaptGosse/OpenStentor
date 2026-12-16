//! Console settings and system information: screen, recorder, storage, network, audio and firmware.
//!
//! Reads never return credentials or identifying data: the network summary only holds flags,
//! and IP addresses come from [`revealed_addresses`], whose result hides them from `Debug`.
//! Writes are limited to the screen and button brightness, the dim timer and the theme.

use std::cmp::Ordering;
use std::fmt;

use opencaster_protocol::{Change, Node, Value};

/// Latest firmware this version of OpenCaster knows about.
pub const KNOWN_LATEST_FIRMWARE: &str = "1.7.7";

/// Official application that installs firmware updates.
pub const UPDATER_URL: &str = "https://rode.com/en/apps/rode-central";

/// Lowest screen brightness OpenCaster will write, so the screen never goes dark.
pub const MIN_SCREEN_BRIGHTNESS: i32 = 26;
pub const MAX_BRIGHTNESS: i32 = 255;

/// Dim timer choices offered for writing, in seconds.
pub const DIM_CHOICES: &[i32] = &[30, 60, 120, 300, 600, 1800];

/// Theme identifiers OpenCaster will write.
pub const THEME_COUNT: i32 = 2;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Screen {
    pub brightness: Option<i32>,
    pub auto_brightness: Option<bool>,
    pub dim_after_seconds: Option<i32>,
    pub inactive_buttons_brightness: Option<i32>,
    pub active_buttons_brightness: Option<i32>,
    pub theme: Option<i32>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct System {
    pub name: Option<String>,
    pub firmware: Option<String>,
    pub update_available: bool,
    pub update_version: Option<String>,
    pub build: Vec<(String, String)>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Volume {
    pub index: usize,
    pub name: Option<String>,
    pub capacity: u64,
    pub free: u64,
    pub inserted: bool,
    pub mounted: bool,
    pub record_destination: bool,
}

impl Volume {
    pub fn used_fraction(&self) -> f32 {
        if self.capacity == 0 {
            return 0.0;
        }
        (self.capacity.saturating_sub(self.free) as f64 / self.capacity as f64) as f32
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RecordState {
    #[default]
    Unknown,
    Idle,
    Recording,
    Paused,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Recording {
    pub state: RecordState,
    pub state_code: Option<i64>,
    pub time_ms: i64,
    pub bytes_per_second: i64,
    pub button_pressed: bool,
    pub count: i64,
    pub total_duration: i64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Network {
    pub present: bool,
    pub wifi_enabled: bool,
    pub wifi_connected: bool,
    pub wifi_key_rejected: bool,
    pub wired_connected: bool,
    pub cellular_enabled: bool,
    pub cellular_connected: bool,
}

impl Network {
    pub fn connected(&self) -> bool {
        self.wifi_connected || self.wired_connected || self.cellular_connected
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Bluetooth {
    pub present: bool,
    pub connected: bool,
    pub visible: bool,
    pub paired: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Link {
    Wired,
    Wifi,
    Cellular,
}

/// An IP address the user asked to see. `Debug` never prints it.
#[derive(Clone, PartialEq, Eq)]
pub struct Address {
    pub link: Link,
    pub ip: String,
}

impl fmt::Debug for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Address").field("link", &self.link).field("ip", &"<hidden>").finish()
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Audio {
    pub sample_rate: Option<f64>,
    pub buffer_size: Option<i64>,
    pub input_channels: Option<i64>,
    pub output_channels: Option<i64>,
    pub input_latency: Option<i64>,
    pub output_latency: Option<i64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FirmwareStatus {
    Unknown,
    UpToDate,
    Older,
    Newer,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Settings {
    pub screen: Screen,
    pub system: System,
    pub volumes: Vec<Volume>,
    pub recording: Recording,
    pub network: Network,
    pub bluetooth: Bluetooth,
    pub audio: Audio,
}

fn node<'a>(tree: &'a Node, name: &str) -> Option<&'a Node> {
    tree.find(name).map(|(_, n)| n)
}

fn int(n: Option<&Node>, key: &str) -> Option<i64> {
    n?.prop(key)?.as_i64()
}

fn int32(n: Option<&Node>, key: &str) -> Option<i32> {
    int(n, key).and_then(|v| i32::try_from(v).ok())
}

fn flag(n: Option<&Node>, key: &str) -> Option<bool> {
    let v = n?.prop(key)?;
    v.as_bool().or_else(|| v.as_i64().map(|i| i != 0))
}

fn text(n: Option<&Node>, key: &str) -> Option<String> {
    n?.prop(key)?.as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string)
}

fn filled(n: Option<&Node>, key: &str) -> bool {
    n.and_then(|n| n.prop(key)).and_then(Value::as_str).is_some_and(|s| !s.trim().is_empty())
}

pub fn screen(tree: &Node) -> Screen {
    let gui = node(tree, "GUI");
    let panel = node(tree, "PHYSICALINTERFACE");
    Screen {
        brightness: int32(panel, "hwScreenBrightness").or_else(|| int32(gui, "screenBrightness")),
        auto_brightness: flag(gui, "autoBrightness"),
        dim_after_seconds: int32(gui, "screenDimAfterSeconds"),
        inactive_buttons_brightness: int32(gui, "inactiveButtonsBrightness"),
        active_buttons_brightness: int32(gui, "activeButtonsBrightness"),
        theme: int32(node(tree, "THEME"), "themeId"),
    }
}

pub fn system(tree: &Node) -> System {
    let sys = node(tree, "SYSTEM");
    let build = node(tree, "BUILD")
        .map(|b| {
            b.props
                .iter()
                .filter(|(k, _)| !crate::is_sensitive(k))
                .filter_map(|(k, v)| {
                    let v = v.as_str()?.trim();
                    (!v.is_empty()).then(|| (k.strip_prefix("build").unwrap_or(k).to_string(), v.to_string()))
                })
                .collect()
        })
        .unwrap_or_default();
    System {
        name: text(sys, "systemName"),
        firmware: text(sys, "systemFirmwareVersion"),
        update_available: flag(sys, "appUpdateAvailable").unwrap_or(false)
            || flag(sys, "osUpdateAvailable").unwrap_or(false),
        update_version: text(sys, "updateVersion"),
        build,
    }
}

fn volume_state(text: &str) -> Option<(u64, u64)> {
    let mut parts = text.split('|');
    let capacity = parts.next()?.trim().parse().ok()?;
    let free = parts.next()?.trim().parse().ok()?;
    Some((capacity, free))
}

pub fn volumes(tree: &Node) -> Vec<Volume> {
    let Some(sys) = node(tree, "SYSTEM") else { return Vec::new() };
    sys.children_named("STORAGEVOLUME")
        .enumerate()
        .map(|(index, (_, v))| {
            let v = Some(v);
            let state = text(v, "storageVolumeState").as_deref().and_then(volume_state);
            let direct = (
                int(v, "storageVolumeCapacity").and_then(|c| u64::try_from(c).ok()).unwrap_or(0),
                int(v, "storageVolumeFree").and_then(|c| u64::try_from(c).ok()).unwrap_or(0),
            );
            let (capacity, free) = match state {
                Some((c, f)) if c > 0 => (c, f.min(c)),
                _ => (direct.0, direct.1.min(direct.0)),
            };
            Volume {
                index,
                name: text(v, "storageVolumeName"),
                capacity,
                free,
                inserted: flag(v, "storageVolumeInserted").unwrap_or(false) || capacity > 0,
                mounted: flag(v, "storageVolumeMounted").unwrap_or(false),
                record_destination: flag(v, "storageVolumeRecDestination").unwrap_or(false),
            }
        })
        .collect()
}

pub fn recording(tree: &Node) -> Recording {
    let rec = node(tree, "RECORDER");
    let code = int(rec, "recordState");
    let time_ms = int(rec, "recordTimeMs").unwrap_or(0);
    let state = match code {
        None => RecordState::Unknown,
        Some(1) => RecordState::Recording,
        Some(2) => RecordState::Paused,
        Some(_) if time_ms > 0 => RecordState::Paused,
        Some(_) => RecordState::Idle,
    };
    let list = node(tree, "RECORDINGS");
    Recording {
        state,
        state_code: code,
        time_ms,
        bytes_per_second: int(rec, "recordBytesPerSecond").unwrap_or(0),
        button_pressed: flag(node(tree, "RECBUTTON"), "recButtonPressed").unwrap_or(false),
        count: int(list, "recordingTotalCount").unwrap_or(0),
        total_duration: int(list, "recordingTotalDuration").unwrap_or(0),
    }
}

pub fn network(tree: &Node) -> Network {
    let net = node(tree, "NETWORK");
    let wifi_enabled = flag(net, "wifi").unwrap_or(false);
    Network {
        present: net.is_some(),
        wifi_enabled,
        wifi_connected: wifi_enabled && filled(net, "wifiIpAddress"),
        wifi_key_rejected: flag(net, "wifiIncorrectPSK").unwrap_or(false),
        wired_connected: flag(net, "wiredConnected").unwrap_or(false),
        cellular_enabled: flag(net, "cellEnabled").unwrap_or(false),
        cellular_connected: flag(net, "cellEnabled").unwrap_or(false) && filled(net, "cellIpAddress"),
    }
}

/// IP addresses of the connected links. Call only after the user asked to reveal them,
/// and never log the result.
pub fn revealed_addresses(tree: &Node) -> Vec<Address> {
    let net = node(tree, "NETWORK");
    [(Link::Wired, "ipAddress"), (Link::Wifi, "wifiIpAddress"), (Link::Cellular, "cellIpAddress")]
        .into_iter()
        .filter_map(|(link, key)| Some(Address { link, ip: text(net, key)? }))
        .collect()
}

pub fn bluetooth(tree: &Node) -> Bluetooth {
    let net = node(tree, "NETWORK");
    let paired = net
        .map(|n| {
            n.props
                .iter()
                .filter(|(k, v)| {
                    k.starts_with("btPairedNumber") && v.as_str().is_some_and(|s| !s.trim().is_empty())
                })
                .count()
        })
        .unwrap_or(0);
    Bluetooth {
        present: net.is_some_and(|n| n.props.iter().any(|(k, _)| k.starts_with("bt"))),
        connected: filled(net, "btConnectedAddress"),
        visible: flag(net, "btVisible").unwrap_or(false),
        paired,
    }
}

pub fn audio(tree: &Node) -> Audio {
    let a = node(tree, "AUDIO");
    Audio {
        sample_rate: a.and_then(|n| n.prop("audioSampleRate")).and_then(Value::as_f64).filter(|r| *r > 0.0),
        buffer_size: int(a, "audioBufferSize"),
        input_channels: int(a, "audioInputChannels"),
        output_channels: int(a, "audioOutputChannels"),
        input_latency: int(a, "audioInputLatency"),
        output_latency: int(a, "audioOuputLatency").or_else(|| int(a, "audioOutputLatency")),
    }
}

pub fn read(tree: &Node) -> Settings {
    Settings {
        screen: screen(tree),
        system: system(tree),
        volumes: volumes(tree),
        recording: recording(tree),
        network: network(tree),
        bluetooth: bluetooth(tree),
        audio: audio(tree),
    }
}

fn version_parts(v: &str) -> Option<Vec<u64>> {
    v.trim().trim_start_matches(['v', 'V']).split('.').map(|p| p.trim().parse().ok()).collect()
}

/// Compares two dotted versions such as `1.7.7`; missing parts count as zero.
pub fn compare_versions(a: &str, b: &str) -> Option<Ordering> {
    let (mut a, mut b) = (version_parts(a)?, version_parts(b)?);
    let len = a.len().max(b.len());
    a.resize(len, 0);
    b.resize(len, 0);
    Some(a.cmp(&b))
}

pub fn firmware_status(installed: Option<&str>) -> FirmwareStatus {
    match installed.and_then(|v| compare_versions(v, KNOWN_LATEST_FIRMWARE)) {
        None => FirmwareStatus::Unknown,
        Some(Ordering::Equal) => FirmwareStatus::UpToDate,
        Some(Ordering::Less) => FirmwareStatus::Older,
        Some(Ordering::Greater) => FirmwareStatus::Newer,
    }
}

fn same_kind(current: Option<&Value>, v: i32) -> Value {
    match current {
        Some(Value::Double(_)) => Value::Double(f64::from(v)),
        _ => Value::Int(v),
    }
}

fn write(tree: &Node, node_name: &str, key: &str, v: i32) -> Option<Change> {
    let (path, n) = tree.find(node_name)?;
    Some(Change::PropertyChanged { path, name: key.into(), value: same_kind(n.prop(key), v) })
}

/// Writes that set the screen brightness (0 to 255, never below [`MIN_SCREEN_BRIGHTNESS`]).
pub fn screen_brightness_writes(tree: &Node, brightness: i32) -> Vec<Change> {
    let v = brightness.clamp(MIN_SCREEN_BRIGHTNESS, MAX_BRIGHTNESS);
    let mut out: Vec<Change> =
        write(tree, "PHYSICALINTERFACE", "hwScreenBrightness", v).into_iter().collect();
    if node(tree, "GUI").is_some_and(|g| g.prop("screenBrightness").is_some()) {
        out.extend(write(tree, "GUI", "screenBrightness", v));
    }
    out
}

/// Sets the dim timer to the nearest of [`DIM_CHOICES`].
pub fn dim_timer_write(tree: &Node, seconds: i32) -> Option<Change> {
    let v = DIM_CHOICES.iter().copied().min_by_key(|c| (c - seconds).abs())?;
    write(tree, "GUI", "screenDimAfterSeconds", v)
}

pub fn inactive_buttons_write(tree: &Node, brightness: i32) -> Option<Change> {
    write(tree, "GUI", "inactiveButtonsBrightness", brightness.clamp(0, MAX_BRIGHTNESS))
}

/// Selects a theme; identifiers outside `0..THEME_COUNT` are refused.
pub fn theme_write(tree: &Node, theme: i32) -> Option<Change> {
    (0..THEME_COUNT).contains(&theme).then(|| write(tree, "THEME", "themeId", theme))?
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(name: &str, props: &[(&str, Value)]) -> Node {
        let mut n = Node::new(name);
        for (k, v) in props {
            n.set(k, v.clone());
        }
        n
    }

    fn tree() -> Node {
        let mut root = Node::new("Rodecaster");
        root.children.push(with("PHYSICALINTERFACE", &[("hwScreenBrightness", Value::Int(200))]));
        root.children.push(with(
            "GUI",
            &[
                ("screenBrightness", Value::Int(200)),
                ("screenDimAfterSeconds", Value::Int(300)),
                ("inactiveButtonsBrightness", Value::Int(113)),
                ("autoBrightness", Value::Int(0)),
            ],
        ));
        let mut sys = with(
            "SYSTEM",
            &[
                ("systemFirmwareVersion", Value::String("1.7.7".into())),
                ("systemName", Value::String("Desk".into())),
                ("systemSerialNumber", Value::String("XX0000000".into())),
                ("appUpdateAvailable", Value::Bool(false)),
            ],
        );
        sys.children
            .push(with("STORAGEVOLUME", &[("storageVolumeState", Value::String("1000|250|0|1|1".into()))]));
        sys.children.push(with("STORAGEVOLUME", &[("storageVolumeInserted", Value::Bool(false))]));
        root.children.push(sys);
        root.children.push(with(
            "NETWORK",
            &[
                ("wifi", Value::Bool(true)),
                ("wifiIpAddress", Value::String("192.0.2.10".into())),
                ("wifiSSID", Value::String("home".into())),
                ("wifiPSK", Value::String("not-a-real-key".into())),
                ("btConnectedAddress", Value::String(String::new())),
                ("btPairedNumber1", Value::String("AA".into())),
                ("btVisible", Value::Bool(false)),
            ],
        ));
        root.children.push(with("THEME", &[("themeId", Value::Int(0))]));
        root.children
            .push(with("RECORDER", &[("recordState", Value::Int(1)), ("recordTimeMs", Value::Int(5000))]));
        root.children.push(with("AUDIO", &[("audioSampleRate", Value::Double(48000.0))]));
        root
    }

    #[test]
    fn reads_screen_and_system() {
        let s = read(&tree());
        assert_eq!(s.screen.brightness, Some(200));
        assert_eq!(s.screen.dim_after_seconds, Some(300));
        assert_eq!(s.screen.auto_brightness, Some(false));
        assert_eq!(s.system.firmware.as_deref(), Some("1.7.7"));
        assert_eq!(s.system.name.as_deref(), Some("Desk"));
        assert_eq!(s.recording.state, RecordState::Recording);
        assert_eq!(s.audio.sample_rate, Some(48000.0));
        assert_eq!(s.volumes.len(), 2);
        assert_eq!((s.volumes[0].capacity, s.volumes[0].free), (1000, 250));
        assert!((s.volumes[0].used_fraction() - 0.75).abs() < 1e-6);
        assert!(!s.volumes[1].inserted);
    }

    #[test]
    fn network_summary_holds_no_secret() {
        let t = tree();
        let n = network(&t);
        assert!(n.wifi_connected && n.connected());
        let b = bluetooth(&t);
        assert_eq!((b.connected, b.paired), (false, 1));
        let text = format!("{:?} {:?} {:?}", read(&t), revealed_addresses(&t), n);
        for secret in ["192.0.2.10", "home", "not-a-real-key", "XX0000000"] {
            assert!(!text.contains(secret), "{secret} leaked");
        }
        assert_eq!(revealed_addresses(&t)[0].ip, "192.0.2.10");
    }

    #[test]
    fn writes_are_bounded() {
        let t = tree();
        let w = screen_brightness_writes(&t, 0);
        assert_eq!(w.len(), 2);
        assert_eq!(
            w[0],
            Change::PropertyChanged {
                path: vec![0],
                name: "hwScreenBrightness".into(),
                value: Value::Int(MIN_SCREEN_BRIGHTNESS)
            }
        );
        assert_eq!(
            dim_timer_write(&t, 0),
            Some(Change::PropertyChanged {
                path: vec![1],
                name: "screenDimAfterSeconds".into(),
                value: Value::Int(30)
            })
        );
        assert_eq!(
            inactive_buttons_write(&t, 999),
            Some(Change::PropertyChanged {
                path: vec![1],
                name: "inactiveButtonsBrightness".into(),
                value: Value::Int(255)
            })
        );
        assert_eq!(theme_write(&t, THEME_COUNT), None);
        assert!(theme_write(&t, 1).is_some());
        assert_eq!(theme_write(&Node::new("Rodecaster"), 1), None);
    }

    #[test]
    fn firmware_versions_compare() {
        assert_eq!(compare_versions("1.7.7", "1.7.10"), Some(Ordering::Less));
        assert_eq!(compare_versions("1.8", "1.7.7"), Some(Ordering::Greater));
        assert_eq!(compare_versions("v1.7.7", "1.7.7.0"), Some(Ordering::Equal));
        assert_eq!(compare_versions("beta", "1.0"), None);
        assert_eq!(firmware_status(Some(KNOWN_LATEST_FIRMWARE)), FirmwareStatus::UpToDate);
        assert_eq!(firmware_status(Some("1.0.0")), FirmwareStatus::Older);
        assert_eq!(firmware_status(None), FirmwareStatus::Unknown);
    }
}
