//! Console settings and system information: screen, recorder, storage, network, audio and firmware.
//!
//! Reads never return credentials or identifying data: the network summary only holds flags,
//! and IP addresses come from [`revealed_addresses`], whose result hides them from `Debug`.
//! Writes are limited to the screen, the buttons, the haptics, the meters and the theme.

use std::cmp::Ordering;
use std::fmt;

use openstentor_i18n::tr_noop;
use openstentor_protocol::{Change, Node, Value};

use crate::codes::{Coded, coded_enum};
use crate::recordings::{RecordButton, parse_volume_state};

pub use crate::recordings::RecorderState as RecordState;

/// Latest firmware this version of OpenStentor knows about.
pub const KNOWN_LATEST_FIRMWARE: &str = "1.7.7";

/// Official application that installs firmware updates.
pub const UPDATER_URL: &str = "https://rode.com/en/apps/rode-central";

/// Lowest brightness offered for the screen and the buttons.
pub const MIN_SCREEN_BRIGHTNESS: i32 = 8;
pub const MAX_BRIGHTNESS: i32 = 255;

/// Dim timer choices, in seconds; 0 is never.
pub const DIM_CHOICES: &[i32] = &[0, 30, 60, 300, 900, 1800];

/// Theme identifiers OpenStentor will write.
pub const THEME_COUNT: i32 = 2;

coded_enum! {
    /// `systemHapticSetting`.
    pub enum Haptics {
        0 => Off, tr_noop!("Off"), Confirmed;
        1 => OnLongPress, tr_noop!("On long press"), Confirmed;
        2 => Always, tr_noop!("Always"), Confirmed;
    }
}

coded_enum! {
    /// `metering` of the home screen.
    pub enum MeterMode {
        0 => Default, tr_noop!("Default meters"), Confirmed;
        1 => Broadcast, tr_noop!("Broadcast meters"), Confirmed;
    }
}

coded_enum! {
    /// `transferModeType`: what the console shows to the computer over USB.
    pub enum TransferMode {
        0 => Normal, tr_noop!("Normal"), Confirmed;
        /// The SD card, with the recordings, appears as a separate USB device.
        1 => SdCard, tr_noop!("SD card"), Confirmed;
        /// The pad storage appears.
        2 => PadStorage, tr_noop!("Pad storage"), Confirmed;
        /// Publishes the list of shows and exposes no drive.
        3 => ShowList, tr_noop!("Show list"), Confirmed;
    }
}

coded_enum! {
    /// `rcSyncState`.
    pub enum SyncState {
        0 => NotPaired, tr_noop!("Not paired"), Confirmed;
    }
}

coded_enum! {
    /// `presenterSoftware` of the Streamer X.
    pub enum PresenterSoftware {
        0 => PowerPoint, "PowerPoint", Likely;
        1 => Keynote, "Keynote", Likely;
        2 => GoogleSlidesMac, tr_noop!("Google Slides on Mac"), Likely;
        3 => GoogleSlidesWindows, tr_noop!("Google Slides on Windows"), Likely;
    }
}

/// `lang` of the console.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    English,
    Spanish,
    French,
    Italian,
    Portuguese,
    German,
    Russian,
    Korean,
    Chinese,
    Japanese,
}

impl Language {
    pub const ALL: [Language; 10] = [
        Language::English,
        Language::Spanish,
        Language::French,
        Language::Italian,
        Language::Portuguese,
        Language::German,
        Language::Russian,
        Language::Korean,
        Language::Chinese,
        Language::Japanese,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Language::English => "en",
            Language::Spanish => "es",
            Language::French => "fr",
            Language::Italian => "it",
            Language::Portuguese => "pt",
            Language::German => "de",
            Language::Russian => "ru",
            Language::Korean => "ko",
            Language::Chinese => "zh",
            Language::Japanese => "ja",
        }
    }

    pub fn from_code(code: &str) -> Option<Language> {
        Self::ALL.into_iter().find(|l| l.code() == code.trim())
    }

    /// Name in its own language.
    pub fn label(self) -> &'static str {
        match self {
            Language::English => "English",
            Language::Spanish => "Español",
            Language::French => "Français",
            Language::Italian => "Italiano",
            Language::Portuguese => "Português",
            Language::German => "Deutsch",
            Language::Russian => "Русский",
            Language::Korean => "한국어",
            Language::Chinese => "中文",
            Language::Japanese => "日本語",
        }
    }
}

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
    /// Something is in it: said inserted, or mounted, as the internal storage reads `0|1|1`.
    pub inserted: bool,
    pub mounted: bool,
    pub formatted: bool,
    pub record_destination: bool,
}

impl Volume {
    /// Mounted and formatted.
    pub fn usable(&self) -> bool {
        self.mounted && self.formatted
    }

    pub fn used_fraction(&self) -> f32 {
        if self.capacity == 0 {
            return 0.0;
        }
        (self.capacity.saturating_sub(self.free) as f64 / self.capacity as f64) as f32
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Recording {
    /// `Unknown(-1)` when the console reports no state.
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

    /// What to do about the network, in order of what is most likely wrong. `None` when something
    /// is connected.
    pub fn help(&self) -> Option<NetworkHelp> {
        if self.connected() {
            None
        } else if self.wifi_enabled && self.wifi_key_rejected {
            Some(NetworkHelp::WifiPassword)
        } else if self.wifi_enabled {
            Some(NetworkHelp::WifiNotJoined)
        } else {
            Some(NetworkHelp::NothingConfigured)
        }
    }
}

/// What to tell someone whose console is on no network. The console is set up on its own screen:
/// the password of a network is never read nor written here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NetworkHelp {
    /// Wi-Fi is off and there is no cable.
    NothingConfigured,
    /// Wi-Fi is on and has no address.
    WifiNotJoined,
    /// The console says the password was refused.
    WifiPassword,
}

impl NetworkHelp {
    pub fn text(self) -> &'static str {
        match self {
            NetworkHelp::NothingConfigured => {
                tr_noop!(
                    "Plug an Ethernet cable into the console, or turn Wi-Fi on and join a network in the console's own settings."
                )
            }
            NetworkHelp::WifiNotJoined => {
                tr_noop!(
                    "Wi-Fi is on but the console has no address. Join your network again in the console's own settings, and check that it is in range."
                )
            }
            NetworkHelp::WifiPassword => {
                tr_noop!(
                    "The console says the Wi-Fi password was refused. Enter it again in the console's own settings."
                )
            }
        }
    }

    pub fn shown(self) -> String {
        openstentor_i18n::translate("", self.text())
    }
}

impl Bluetooth {
    /// What to do when no phone is connected; `None` when one is.
    pub fn help(&self) -> Option<&'static str> {
        if !self.present || self.connected {
            None
        } else if self.paired == 0 {
            Some(tr_noop!(
                "To connect a phone, open Bluetooth in the console's own settings, then choose the console on the phone."
            ))
        } else {
            Some(tr_noop!(
                "A phone is paired but not connected. Switch Bluetooth on in the phone, then choose the console in its list."
            ))
        }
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

pub fn volumes(tree: &Node) -> Vec<Volume> {
    let Some(sys) = node(tree, "SYSTEM") else { return Vec::new() };
    sys.children_named("STORAGEVOLUME")
        .enumerate()
        .map(|(index, (_, v))| {
            let v = Some(v);
            let state = text(v, "storageVolumeState").as_deref().and_then(parse_volume_state);
            let direct = (
                int(v, "storageVolumeCapacity").and_then(|c| u64::try_from(c).ok()).unwrap_or(0),
                int(v, "storageVolumeFree").and_then(|c| u64::try_from(c).ok()).unwrap_or(0),
            );
            let (capacity, free) = match state.and_then(|s| Some((s.capacity?, s.free.unwrap_or(0)))) {
                Some((c, f)) if c > 0 => (c, f.min(c)),
                _ => (direct.0, direct.1.min(direct.0)),
            };
            Volume {
                index,
                name: text(v, "storageVolumeName"),
                capacity,
                free,
                inserted: state
                    .and_then(|s| s.inserted.map(|inserted| inserted || s.mounted == Some(true)))
                    .unwrap_or(capacity > 0),
                mounted: state.and_then(|s| s.mounted).unwrap_or(false),
                formatted: state.and_then(|s| s.formatted).unwrap_or(false),
                record_destination: flag(v, "storageVolumeRecDestination").unwrap_or(false),
            }
        })
        .collect()
}

pub fn recording(tree: &Node) -> Recording {
    let rec = node(tree, "RECORDER");
    let code = int(rec, "recordState");
    let list = node(tree, "RECORDINGS");
    Recording {
        state: code.map(RecordState::from_code).unwrap_or_default(),
        state_code: code,
        time_ms: int(rec, "recordTimeMs").unwrap_or(0),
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

/// What the console does when the user touches it, and how it identifies itself.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Behaviour {
    pub haptics: Option<Haptics>,
    pub meters: Option<MeterMode>,
    pub broadcast_meters: Option<bool>,
    pub midi_control: Option<bool>,
    pub record_button: Option<RecordButton>,
    pub language: Option<Language>,
    pub transfer_mode: Option<TransferMode>,
    /// `systemChannelSelected`: the channel chosen on the console, `None` for none.
    pub selected_channel: Option<i64>,
    pub buttons_locked: Option<bool>,
    pub headphones_silenced: Option<bool>,
    pub line_outputs_silenced: Option<bool>,
    /// Position in the list of 137 time zones, west to east (49 is Amsterdam, Berlin, Rome).
    pub timezone: Option<i64>,
    pub sync_state: Option<SyncState>,
    /// `rcSyncDeviceModel`: -1 when no RØDECaster Video is paired, other codes unknown.
    pub sync_device_model: Option<i64>,
    /// `presenterMode` (Streamer X): 0 to 3, meaning of each unknown.
    pub presenter_mode: Option<i64>,
    pub presenter_software: Option<PresenterSoftware>,
    /// `usb1Connected`: the computer is connected on USB 1.
    pub usb1_connected: Option<bool>,
    /// `systemDateTime24h`: 24 hours when true, 12 hours with am and pm otherwise.
    pub clock_24h: Option<bool>,
    /// `systemDateTimeDaylightSavings`. Read only: the console stores a write and leaves its clock alone.
    pub daylight_saving: Option<bool>,
    /// `systemDateTimeOnHome`: the clock is drawn on the home screen.
    pub clock_on_home: Option<bool>,
}

/// Firmware update progress, read only. Starting an update is not offered.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FirmwareUpdate {
    pub checking: Option<bool>,
    pub no_internet: Option<bool>,
    /// 0 to 100.
    pub download_progress: Option<f64>,
    pub downloaded: Option<bool>,
    /// 5000 when the installation starts, 10000 when it is done or at rest.
    pub install_progress: Option<i64>,
    pub complete: Option<bool>,
}

pub fn firmware_update(tree: &Node) -> FirmwareUpdate {
    let sys = node(tree, "SYSTEM");
    FirmwareUpdate {
        checking: flag(sys, "updateChecking"),
        no_internet: flag(sys, "updateNoInternet"),
        download_progress: sys.and_then(|n| n.prop("updateDownloadProgress")).and_then(Value::as_f64),
        downloaded: flag(sys, "updateDownloaded"),
        install_progress: int(sys, "updateInstalledProgress"),
        complete: flag(sys, "updateComplete"),
    }
}

pub fn behaviour(tree: &Node) -> Behaviour {
    let sys = node(tree, "SYSTEM");
    let gui = node(tree, "GUI");
    Behaviour {
        haptics: sys.and_then(|n| Haptics::read(n, "systemHapticSetting")),
        meters: gui.and_then(|n| MeterMode::read(n, "metering")),
        broadcast_meters: flag(gui, "broadcastMeters"),
        midi_control: flag(sys, "systemMidiControl"),
        record_button: sys.and_then(|n| RecordButton::read(n, "systemRecButtonSetting")),
        language: text(gui, "lang").as_deref().and_then(Language::from_code),
        transfer_mode: sys.and_then(|n| TransferMode::read(n, "transferModeType")),
        selected_channel: int(sys, "systemChannelSelected").filter(|c| *c >= 0),
        buttons_locked: flag(sys, "disableAllPhysicalButtons"),
        headphones_silenced: flag(sys, "disableAllHeadphoneOutputs"),
        line_outputs_silenced: flag(sys, "disableAllLineoutOutputs"),
        timezone: int(sys, "systemDateTimezone"),
        sync_state: sys.and_then(|n| SyncState::read(n, "rcSyncState")),
        sync_device_model: int(sys, "rcSyncDeviceModel"),
        presenter_mode: int(sys, "presenterMode"),
        presenter_software: sys.and_then(|n| PresenterSoftware::read(n, "presenterSoftware")),
        usb1_connected: flag(sys, "usb1Connected"),
        clock_24h: flag(sys, "systemDateTime24h"),
        daylight_saving: flag(sys, "systemDateTimeDaylightSavings"),
        clock_on_home: flag(sys, "systemDateTimeOnHome"),
    }
}

/// A text the user asked to see (a network name, an account). `Debug` never prints it.
#[derive(Clone, PartialEq, Eq)]
pub struct Revealed(String);

impl Revealed {
    pub(crate) fn new(text: String) -> Revealed {
        Revealed(text)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Revealed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Revealed(<hidden>)")
    }
}

/// Name of the Wi-Fi network the console is set to join. Call only after the user asked, and
/// never log the result. The password is never read.
pub fn revealed_wifi_name(tree: &Node) -> Option<Revealed> {
    text(node(tree, "NETWORK"), "wifiSSID").map(Revealed)
}

/// State of a call slot, from `sipSlotCallState`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallState {
    Idle,
    Connecting,
    Active,
    Expiring,
    Unknown,
}

impl CallState {
    fn from_name(name: &str) -> CallState {
        match name.trim().to_ascii_lowercase().as_str() {
            "idle" | "" => CallState::Idle,
            "connecting" => CallState::Connecting,
            "active" => CallState::Active,
            "expiring" => CallState::Expiring,
            _ => CallState::Unknown,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            CallState::Idle => tr_noop!("Free"),
            CallState::Connecting => tr_noop!("Connecting"),
            CallState::Active => tr_noop!("In a call"),
            CallState::Expiring => tr_noop!("Call about to end"),
            CallState::Unknown => tr_noop!("Unknown state"),
        }
    }

    /// [`CallState::label`] in the language in force, for the screen.
    pub fn shown(self) -> String {
        openstentor_i18n::translate("", self.label())
    }

    pub fn is_busy(self) -> bool {
        matches!(self, CallState::Connecting | CallState::Active | CallState::Expiring)
    }
}

/// Reads the state text of a slot: `Idle`, or a small JSON object with a `state` field.
pub fn parse_call_state(raw: &str) -> CallState {
    let raw = raw.trim();
    if raw.starts_with('{') {
        return serde_json::from_str::<serde_json::Value>(raw)
            .ok()
            .and_then(|v| v.get("state")?.as_str().map(CallState::from_name))
            .unwrap_or(CallState::Unknown);
    }
    CallState::from_name(raw)
}

/// One call slot. The figures are what the console sends while the slot is busy; their units are
/// not established, so they are shown as they come and never turned into a verdict.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CallSlot {
    pub index: usize,
    pub state: CallState,
    /// `sipSlotCallQuality`.
    pub quality: Option<i64>,
    /// `sipSlotCallJitter`.
    pub jitter: Option<f64>,
    /// `sipSlotCallBitrate`.
    pub bitrate: Option<f64>,
    /// `sipSlotCallPacketLoss`.
    pub packet_loss: Option<f64>,
    /// `sipSlotCallIsHost`: this console started the call (likely).
    pub is_host: Option<bool>,
}

/// CallMe and SIP: states and the shape of the account, never its secrets.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Calls {
    pub present: bool,
    pub slots: Vec<CallSlot>,
    /// `sipCallHostingEnabled`.
    pub hosting: Option<bool>,
    /// One entry per SIP registration the console lists.
    pub registrations: Vec<bool>,
    pub unit_name: Option<String>,
    pub transport: Option<String>,
    /// A SIP account is filled in (its name and domain are behind [`revealed_account`]).
    pub has_account: bool,
    /// `sipRemainingCalltime`, unit unknown.
    pub remaining_call_time: Option<i64>,
    /// `buildCallMeVersion`.
    pub callme_version: Option<String>,
}

fn collect<'a>(n: &'a Node, name: &str, out: &mut Vec<&'a Node>) {
    if n.name == name {
        out.push(n);
    }
    for c in &n.children {
        collect(c, name, out);
    }
}

pub fn calls(tree: &Node) -> Calls {
    let mut slot_nodes = Vec::new();
    collect(tree, "SIPCALLSLOTS", &mut slot_nodes);
    let mut registration_nodes = Vec::new();
    collect(tree, "SIPREGISTRATION", &mut registration_nodes);
    let calling = node(tree, "SIPCALLING");
    let advanced = node(tree, "SIPADVANCED");
    Calls {
        present: !slot_nodes.is_empty() || calling.is_some() || advanced.is_some(),
        slots: slot_nodes
            .iter()
            .enumerate()
            .map(|(index, n)| CallSlot {
                index,
                state: n
                    .prop("sipSlotCallState")
                    .and_then(Value::as_str)
                    .map_or(CallState::Idle, parse_call_state),
                quality: int(Some(n), "sipSlotCallQuality"),
                jitter: n.prop("sipSlotCallJitter").and_then(Value::as_f64),
                bitrate: n.prop("sipSlotCallBitrate").and_then(Value::as_f64),
                packet_loss: n.prop("sipSlotCallPacketLoss").and_then(Value::as_f64),
                is_host: flag(Some(n), "sipSlotCallIsHost"),
            })
            .collect(),
        hosting: flag(calling, "sipCallHostingEnabled"),
        registrations: registration_nodes
            .iter()
            .map(|n| flag(Some(n), "sipRegistrationIsRegistered").unwrap_or(false))
            .collect(),
        unit_name: text(advanced, "sipUnitName"),
        transport: text(advanced, "sipAccountTransport"),
        has_account: filled(advanced, "sipAccountUsername") || filled(advanced, "sipAccountDomain"),
        remaining_call_time: int(calling, "sipRemainingCalltime"),
        callme_version: text(node(tree, "BUILD"), "buildCallMeVersion"),
    }
}

/// The SIP account name and domain. Call only after the user asked, and never log the result.
/// The passwords are never read.
pub fn revealed_account(tree: &Node) -> Option<Revealed> {
    let advanced = node(tree, "SIPADVANCED");
    let user = text(advanced, "sipAccountUsername");
    let domain = text(advanced, "sipAccountDomain");
    match (user, domain) {
        (Some(u), Some(d)) => Some(Revealed(format!("{u}@{d}"))),
        (Some(u), None) => Some(Revealed(u)),
        (None, Some(d)) => Some(Revealed(d)),
        (None, None) => None,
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

/// Writes that set the screen brightness (8 to 255).
pub fn screen_brightness_writes(tree: &Node, brightness: i32) -> Vec<Change> {
    let v = brightness.clamp(MIN_SCREEN_BRIGHTNESS, MAX_BRIGHTNESS);
    let mut out: Vec<Change> =
        write(tree, "PHYSICALINTERFACE", "hwScreenBrightness", v).into_iter().collect();
    if node(tree, "GUI").is_some_and(|g| g.prop("screenBrightness").is_some()) {
        out.extend(write(tree, "GUI", "screenBrightness", v));
    }
    out
}

/// Sets the dim timer to the nearest of [`DIM_CHOICES`] (0 is never).
pub fn dim_timer_write(tree: &Node, seconds: i32) -> Option<Change> {
    let v = DIM_CHOICES.iter().copied().min_by_key(|c| (c - seconds).abs())?;
    write(tree, "GUI", "screenDimAfterSeconds", v)
}

pub fn inactive_buttons_write(tree: &Node, brightness: i32) -> Option<Change> {
    write(tree, "GUI", "inactiveButtonsBrightness", brightness.clamp(MIN_SCREEN_BRIGHTNESS, MAX_BRIGHTNESS))
}

pub fn active_buttons_write(tree: &Node, brightness: i32) -> Option<Change> {
    write(tree, "GUI", "activeButtonsBrightness", brightness.clamp(MIN_SCREEN_BRIGHTNESS, MAX_BRIGHTNESS))
}

/// Turns the ambient light sensor on or off.
pub fn auto_brightness_write(tree: &Node, on: bool) -> Option<Change> {
    write(tree, "GUI", "autoBrightness", i32::from(on))
}

pub fn haptics_write(tree: &Node, haptics: Haptics) -> Option<Change> {
    coded_write(tree, "SYSTEM", "systemHapticSetting", haptics)
}

pub fn meter_mode_write(tree: &Node, mode: MeterMode) -> Option<Change> {
    coded_write(tree, "GUI", "metering", mode)
}

pub fn record_button_setting_write(tree: &Node, setting: RecordButton) -> Option<Change> {
    coded_write(tree, "SYSTEM", "systemRecButtonSetting", setting)
}

pub fn midi_control_write(tree: &Node, on: bool) -> Option<Change> {
    write(tree, "SYSTEM", "systemMidiControl", i32::from(on))
}

/// Sends the meters to the computer (`broadcastMeters`).
pub fn broadcast_meters_write(tree: &Node, on: bool) -> Option<Change> {
    let (path, _) = tree.find("GUI")?;
    Some(Change::PropertyChanged { path, name: "broadcastMeters".into(), value: Value::Bool(on) })
}

pub fn language_write(tree: &Node, language: Language) -> Option<Change> {
    let (path, _) = tree.find("GUI")?;
    Some(Change::PropertyChanged { path, name: "lang".into(), value: Value::String(language.code().into()) })
}

fn coded_write<T: Coded>(tree: &Node, node_name: &str, key: &str, code: T) -> Option<Change> {
    if !code.is_known() {
        return None;
    }
    let (path, n) = tree.find(node_name)?;
    let value = match n.prop(key) {
        Some(Value::Double(_)) => Value::Double(code.code() as f64),
        _ => code.value(),
    };
    Some(Change::PropertyChanged { path, name: key.into(), value })
}

fn bool_write(tree: &Node, node_name: &str, key: &str, on: bool) -> Option<Change> {
    let (path, n) = tree.find(node_name)?;
    let value = match n.prop(key)? {
        Value::Int(_) => Value::Int(i32::from(on)),
        _ => Value::Bool(on),
    };
    Some(Change::PropertyChanged { path, name: key.into(), value })
}

/// Chooses the 24 hour clock (`systemDateTime24h`). Never written to a real console by this
/// application: the caller must hold [`crate::Capability::ClockDisplay`].
pub fn clock_24h_write(tree: &Node, on: bool) -> Option<Change> {
    bool_write(tree, "SYSTEM", "systemDateTime24h", on)
}

/// Shows or hides the clock on the home screen (`systemDateTimeOnHome`). Same condition as
/// [`clock_24h_write`].
pub fn clock_on_home_write(tree: &Node, on: bool) -> Option<Change> {
    bool_write(tree, "SYSTEM", "systemDateTimeOnHome", on)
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

    fn text_value(v: &str) -> Value {
        Value::String(v.into())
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
            .push(with("RECORDER", &[("recordState", Value::Int(2)), ("recordTimeMs", Value::Int(5000))]));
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
            dim_timer_write(&t, 20),
            Some(Change::PropertyChanged {
                path: vec![1],
                name: "screenDimAfterSeconds".into(),
                value: Value::Int(30)
            })
        );
        assert!(matches!(dim_timer_write(&t, 0), Some(Change::PropertyChanged { value: Value::Int(0), .. })));
        assert_eq!(
            inactive_buttons_write(&t, 999),
            Some(Change::PropertyChanged {
                path: vec![1],
                name: "inactiveButtonsBrightness".into(),
                value: Value::Int(255)
            })
        );
        assert_eq!(theme_write(&t, THEME_COUNT), None);
        let low = inactive_buttons_write(&t, 0).expect("buttons");
        assert!(
            matches!(low, Change::PropertyChanged { value: Value::Int(v), .. } if v == MIN_SCREEN_BRIGHTNESS)
        );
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

    #[test]
    fn codes_of_the_settings_are_typed() {
        let mut t = tree();
        t.children[1].set("metering", Value::Int(1));
        t.children[1].set("lang", Value::String("fr".into()));
        t.children[1].set("broadcastMeters", Value::Bool(true));
        t.children[2].set("systemHapticSetting", Value::Int(2));
        t.children[2].set("systemRecButtonSetting", Value::Int(1));
        t.children[2].set("transferModeType", Value::Int(1));
        t.children[2].set("systemChannelSelected", Value::Int(-1));
        t.children[2].set("boardType", Value::Int(1));
        let b = behaviour(&t);
        assert_eq!(b.haptics, Some(Haptics::Always));
        assert_eq!(b.meters, Some(MeterMode::Broadcast));
        assert_eq!(b.record_button, Some(RecordButton::ShortStops));
        assert_eq!(b.language, Some(Language::French));
        assert_eq!(b.transfer_mode, Some(TransferMode::SdCard));
        assert_eq!(b.selected_channel, None);
        assert_eq!(TransferMode::from_code(2), TransferMode::PadStorage);
        assert_eq!(TransferMode::from_code(4), TransferMode::Unknown(4));
        assert_eq!(Language::from_code("zz"), None);
        for l in Language::ALL {
            assert_eq!(Language::from_code(l.code()), Some(l));
        }
        assert_eq!(behaviour(&Node::new("Rodecaster")), Behaviour::default());
    }

    #[test]
    fn coded_writes_use_the_stored_kind_and_refuse_unknown_codes() {
        let t = tree();
        assert_eq!(
            haptics_write(&t, Haptics::OnLongPress),
            Some(Change::PropertyChanged {
                path: vec![2],
                name: "systemHapticSetting".into(),
                value: Value::Int(1)
            })
        );
        assert_eq!(haptics_write(&t, Haptics::Unknown(9)), None);
        assert!(meter_mode_write(&t, MeterMode::Broadcast).is_some());
        assert!(language_write(&t, Language::German).is_some());
        assert!(matches!(
            auto_brightness_write(&t, true),
            Some(Change::PropertyChanged { value: Value::Int(1), .. })
        ));
    }

    #[test]
    fn calls_show_states_and_never_secrets() {
        let mut t = tree();
        t.children.push(with("SIPCALLSLOTS", &[("sipSlotCallState", text_value("Idle"))]));
        t.children.push(with(
            "SIPCALLSLOTS",
            &[("sipSlotCallState", text_value(r#"{"state":"Active","reason":"x"}"#))],
        ));
        t.children.push(with("SIPCALLING", &[("sipCallHostingEnabled", Value::Bool(true))]));
        t.children.push(with("SIPREGISTRATION", &[("sipRegistrationIsRegistered", Value::Bool(true))]));
        t.children.push(with(
            "SIPADVANCED",
            &[
                ("sipAccountUsername", text_value("someone")),
                ("sipAccountDomain", text_value("sip.example.invalid")),
                ("sipAccountPassword", text_value("not-a-real-password")),
                ("sipUnitName", text_value("Studio")),
            ],
        ));
        let c = calls(&t);
        assert_eq!(c.slots.len(), 2);
        assert_eq!(c.slots[0].state, CallState::Idle);
        assert_eq!(c.slots[1].state, CallState::Active);
        assert!(c.slots[1].state.is_busy());
        assert_eq!(c.hosting, Some(true));
        assert_eq!(c.registrations, vec![true]);
        assert!(c.has_account);
        let shown = format!("{c:?} {:?}", revealed_account(&t));
        for secret in ["someone", "sip.example.invalid", "not-a-real-password"] {
            assert!(!shown.contains(secret), "{secret} leaked");
        }
        assert_eq!(revealed_account(&t).expect("account").as_str(), "someone@sip.example.invalid");
        assert_eq!(parse_call_state("{broken"), CallState::Unknown);
        assert_eq!(parse_call_state("Idle"), CallState::Idle);
        assert!(!calls(&Node::new("Rodecaster")).present);
    }

    #[test]
    fn the_wifi_name_is_revealed_only_on_request() {
        let t = tree();
        assert_eq!(revealed_wifi_name(&t).expect("name").as_str(), "home");
        assert!(!format!("{:?}", revealed_wifi_name(&t)).contains("home"));
        assert_eq!(revealed_wifi_name(&Node::new("Rodecaster")), None);
    }

    #[test]
    fn the_clock_is_read_and_its_two_switches_keep_the_kind_the_console_uses() {
        let mut t = tree();
        t.children[2].set("systemDateTime24h", Value::Bool(false));
        t.children[2].set("systemDateTimeOnHome", Value::Int(1));
        t.children[2].set("systemDateTimeDaylightSavings", Value::Bool(true));
        t.children[2].set("systemDateTimezone", Value::Int(49));
        let b = behaviour(&t);
        assert_eq!(
            (b.clock_24h, b.clock_on_home, b.daylight_saving, b.timezone),
            (Some(false), Some(true), Some(true), Some(49))
        );
        assert!(matches!(
            clock_24h_write(&t, true),
            Some(Change::PropertyChanged { value: Value::Bool(true), .. })
        ));
        assert!(matches!(
            clock_on_home_write(&t, false),
            Some(Change::PropertyChanged { value: Value::Int(0), .. })
        ));
        assert_eq!(clock_24h_write(&Node::new("Rodecaster"), true), None);
        assert_eq!(
            clock_24h_write(&tree(), true),
            None,
            "a console that does not report it is not written to"
        );
    }

    #[test]
    fn a_console_on_no_network_is_told_what_to_do_and_one_that_is_online_is_not() {
        let online = Network { present: true, wired_connected: true, ..Network::default() };
        assert_eq!(online.help(), None);
        let nothing = Network { present: true, ..Network::default() };
        assert_eq!(nothing.help(), Some(NetworkHelp::NothingConfigured));
        let away = Network { present: true, wifi_enabled: true, ..Network::default() };
        assert_eq!(away.help(), Some(NetworkHelp::WifiNotJoined));
        let refused = Network { wifi_key_rejected: true, ..away };
        assert_eq!(refused.help(), Some(NetworkHelp::WifiPassword));
        let paired = Bluetooth { present: true, paired: 1, ..Bluetooth::default() };
        assert!(paired.help().is_some());
        assert!(Bluetooth { present: true, connected: true, ..paired }.help().is_none());
        assert!(Bluetooth::default().help().is_none());
    }

    #[test]
    fn the_figures_of_a_call_slot_are_read_and_the_address_of_the_other_side_is_not() {
        let mut t = tree();
        t.children.push(with(
            "SIPCALLSLOTS",
            &[
                ("sipSlotCallState", text_value(r#"{"state":"Connecting","reason":""}"#)),
                ("sipSlotCallQuality", Value::Int(4)),
                ("sipSlotCallJitter", Value::Double(12.5)),
                ("sipSlotCallBitrate", Value::Double(64000.0)),
                ("sipSlotCallPacketLoss", Value::Double(0.5)),
                ("sipSlotCallIsHost", Value::Bool(true)),
                ("sipSlotCallAddress", text_value("198.51.100.9")),
                ("sipSlotCallUUID", text_value("11111111-2222")),
            ],
        ));
        let slot = calls(&t).slots[0];
        assert_eq!(slot.state, CallState::Connecting);
        assert_eq!(
            (slot.quality, slot.jitter, slot.bitrate, slot.packet_loss),
            (Some(4), Some(12.5), Some(64000.0), Some(0.5))
        );
        assert_eq!(slot.is_host, Some(true));
        let shown = format!("{:?}", calls(&t));
        assert!(!shown.contains("198.51.100.9") && !shown.contains("11111111"));
    }

    #[test]
    fn volume_flags_come_from_the_state() {
        let v = volumes(&tree());
        assert!(v[0].usable() && v[0].mounted && v[0].formatted);
        assert!(!v[1].usable());
    }
}
