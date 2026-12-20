use openstentor_device::Coded;
use openstentor_device::inputs::TransmitterModel;
use openstentor_device::recordings::{RecordButton, VolumeKind};
use openstentor_device::settings::{
    self, Address, Behaviour, Bluetooth, Calls, DIM_CHOICES, FirmwareStatus, FirmwareUpdate, Haptics,
    KNOWN_LATEST_FIRMWARE, Language, Link, MAX_BRIGHTNESS, MIN_SCREEN_BRIGHTNESS, MeterMode, Network,
    RecordState, Revealed, Settings, SyncState, TransferMode, UPDATER_URL,
};
use openstentor_device::wireless::{self, Presence, Transmitter};
use openstentor_i18n::{self as i18n, tr};
use openstentor_protocol::Node;
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};

use crate::pages::Editor;
use crate::pages::settings_index::{self, Section};
use crate::window::At;
use crate::{AppWindow, SearchHit, SettingsPage, SettingsRow, SettingsVolume, UnderTest};

mod undo;

use undo::Recorder;

/// What the user may ask to see. It stays here, off the interface, until it is asked for.
#[derive(Default)]
struct Held {
    network: Network,
    bluetooth: Bluetooth,
    calls: Calls,
    addresses: Vec<Address>,
    wifi_name: Option<Revealed>,
    account: Option<Revealed>,
    wireless: Vec<(Transmitter, Option<bool>)>,
    serials: Vec<Option<Revealed>>,
}

/// Position of the time zone the console shows for Amsterdam, Berlin and Rome.
const CENTRAL_EUROPE: i64 = 49;
const TIME_ZONES: i64 = 137;

fn to_percent(raw: i32) -> i32 {
    (raw.clamp(0, MAX_BRIGHTNESS) * 100 + MAX_BRIGHTNESS / 2) / MAX_BRIGHTNESS
}

fn from_percent(percent: i32) -> i32 {
    (percent.clamp(0, 100) * MAX_BRIGHTNESS + 50) / 100
}

pub fn duration_text(seconds: i64) -> String {
    match seconds {
        s if s <= 0 => tr!("off"),
        s if s < 60 => tr!("{s} s", s = s),
        s if s < 3600 && s % 60 == 0 => tr!("{m} min", m = s / 60),
        s if s < 3600 => tr!("{m} min {s} s", m = s / 60, s = s % 60),
        s => tr!("{h} h {m} min", h = s / 3600, m = format!("{:02}", (s % 3600) / 60)),
    }
}

pub use openstentor_device::transfer::size_text;

pub fn build_label(key: &str) -> String {
    let mut out = String::new();
    for (i, c) in key.chars().enumerate() {
        if c.is_ascii_uppercase() && i > 0 {
            out.push(' ');
            out.push(c.to_ascii_lowercase());
        } else {
            out.push(c);
        }
    }
    out.replace("git sha", "commit").replacen("Gui ", "GUI ", 1)
}

/// [`build_label`] in the language of the person, for the parts of the firmware that are known.
fn build_shown(key: &str) -> String {
    match key {
        "MixerVersion" => tr!("Mixer version"),
        "MixerModulesGitSha" => tr!("Mixer modules commit"),
        "CallMeVersion" => tr!("CallMe version"),
        "GuiVersion" => tr!("GUI version"),
        "GuiModulesGitSha" => tr!("GUI modules commit"),
        other => build_label(other),
    }
}

fn dim_choices() -> Vec<SharedString> {
    DIM_CHOICES
        .iter()
        .map(|s| if *s == 0 { tr!("Never").into() } else { duration_text(i64::from(*s)).into() })
        .collect()
}

fn labels<T: Coded>() -> Vec<SharedString> {
    T::known().iter().map(|c| c.shown().into()).collect()
}

fn code_index<T: Coded>(value: Option<T>) -> i32 {
    value.and_then(|v| T::known().iter().position(|k| k.code() == v.code())).map_or(-1, |i| i as i32)
}

fn code_at<T: Coded>(index: i32) -> Option<T> {
    usize::try_from(index).ok().and_then(|i| T::known().get(i)).copied()
}

fn language_choices() -> Vec<SharedString> {
    Language::ALL.iter().map(|l| l.label().into()).collect()
}

fn row(key: &str, label: &str, value: impl Into<SharedString>) -> SettingsRow {
    SettingsRow {
        key: key.into(),
        label: label.into(),
        value: value.into(),
        raw: SharedString::new(),
        note: SharedString::new(),
        warn: false,
        raw_only: false,
        group: false,
        full: SharedString::new(),
    }
}

trait RowExt {
    fn raw(self, raw: impl Into<SharedString>) -> Self;
    fn note(self, note: impl Into<SharedString>) -> Self;
    fn warn(self, warn: bool) -> Self;
    fn advanced(self) -> Self;
    fn group(self) -> Self;
    fn full(self, full: impl Into<SharedString>) -> Self;
}

impl RowExt for SettingsRow {
    fn raw(mut self, raw: impl Into<SharedString>) -> Self {
        self.raw = raw.into();
        self
    }

    fn note(mut self, note: impl Into<SharedString>) -> Self {
        self.note = note.into();
        self
    }
    fn warn(mut self, warn: bool) -> Self {
        self.warn = warn;
        self
    }

    fn advanced(mut self) -> Self {
        self.raw_only = true;
        self
    }

    fn group(mut self) -> Self {
        self.group = true;
        self
    }

    fn full(mut self, full: impl Into<SharedString>) -> Self {
        self.full = full.into();
        self
    }
}

fn set_rows<T: Clone + PartialEq + 'static>(current: ModelRc<T>, rows: Vec<T>, set: impl FnOnce(ModelRc<T>)) {
    let same = current.row_count() == rows.len()
        && rows.iter().enumerate().all(|(i, r)| current.row_data(i).as_ref() == Some(r));
    if !same {
        set(ModelRc::new(VecModel::from(rows)));
    }
}

fn yes_no(on: bool) -> String {
    if on { tr!("On") } else { tr!("Off") }
}

fn screen_rows(s: &Settings) -> Vec<SettingsRow> {
    s.screen
        .theme
        .map(|t| {
            row("theme", &tr!("Theme of the screen"), tr!("Theme {number}, to be confirmed", number = t + 1))
                .raw(tr!("Code {value}", value = t))
                .advanced()
        })
        .into_iter()
        .collect()
}

fn zone_row(zone: i64) -> SettingsRow {
    let value =
        if zone == CENTRAL_EUROPE { tr!("Amsterdam, Berlin, Rome") } else { tr!("Set on the console") };
    row("timezone", &tr!("Time zone"), value).raw(tr!(
        "Zone {zone} of {total}, from west to east",
        zone = zone,
        total = TIME_ZONES
    ))
}

fn lock_row(b: &Behaviour) -> SettingsRow {
    let mut active = Vec::new();
    if b.buttons_locked == Some(true) {
        active.push(tr!("keys locked"));
    }
    if b.headphones_silenced == Some(true) {
        active.push(tr!("headphones silenced"));
    }
    if b.line_outputs_silenced == Some(true) {
        active.push(tr!("line outputs silenced"));
    }
    if active.is_empty() {
        row("locks", &tr!("Locks"), tr!("locks" => "None")).advanced()
    } else {
        let text = active.join(", ");
        let mut chars = text.chars();
        let text: String = chars.next().map(|c| c.to_uppercase().chain(chars).collect()).unwrap_or_default();
        row("locks", &tr!("Locks"), text).warn(true)
    }
}

fn behaviour_rows(b: &Behaviour) -> Vec<SettingsRow> {
    let mut rows = Vec::new();
    if let Some(zone) = b.timezone {
        rows.push(zone_row(zone));
    }
    if b.timezone.is_some() || b.clock_24h.is_some() || b.clock_on_home.is_some() {
        rows.push(
            row("datetime", &tr!("Date and time"), tr!("Not sent by the console"))
                .note(tr!("It has no setting that sends them. Read them on the console.")),
        );
    }
    if let Some(on) = b.daylight_saving {
        rows.push(
            row("daylight", &tr!("Daylight saving"), yes_no(on))
                .raw(tr!("Read only: the console accepts a written value and leaves its clock alone"))
                .advanced(),
        );
    }
    if let Some(mode) = b.transfer_mode {
        rows.push(
            row("usb-mode", &tr!("USB mode"), mode.shown())
                .raw(tr!("Code {value}", value = mode.code()))
                .warn(mode != TransferMode::Normal),
        );
    }
    if b.buttons_locked.is_some() || b.headphones_silenced.is_some() || b.line_outputs_silenced.is_some() {
        rows.push(lock_row(b));
    }
    if let Some(on) = b.broadcast_meters {
        rows.push(
            row("meters-broadcast", &tr!("Meters sent to the computer"), yes_no(on))
                .raw(tr!("Probably the meters sent to the computer, to be confirmed"))
                .advanced(),
        );
    }
    if let Some(c) = b.selected_channel {
        rows.push(
            row("selected-channel", &tr!("Channel selected on the console"), (c + 1).to_string()).advanced(),
        );
    }
    if let Some(on) = b.usb1_connected {
        rows.push(
            row("usb1", &tr!("Computer on USB 1"), if on { tr!("Connected") } else { tr!("Not connected") })
                .advanced(),
        );
    }
    rows
}

fn firmware_text(status: FirmwareStatus, s: &Settings) -> (String, bool) {
    if s.system.update_available {
        let text = match &s.system.update_version {
            Some(v) => tr!("Update {version} available", version = v),
            None => tr!("Update available"),
        };
        return (text, true);
    }
    match status {
        FirmwareStatus::UpToDate => (tr!("Up to date"), false),
        FirmwareStatus::Older => (tr!("A newer firmware exists"), true),
        FirmwareStatus::Newer => (tr!("Newer than the latest known release"), false),
        FirmwareStatus::Unknown => (tr!("Unknown"), false),
    }
}

fn updater_text(u: &FirmwareUpdate) -> Option<String> {
    if u.no_internet == Some(true) {
        Some(tr!("The console cannot reach the update server"))
    } else if u.checking == Some(true) {
        Some(tr!("Checking for an update"))
    } else if let Some(p) = u.download_progress.filter(|p| *p > 0.0 && *p < 100.0) {
        Some(tr!("Downloading {percent} %", percent = i18n::decimal(p, 0)))
    } else if u.install_progress.is_some_and(|p| p == 5000) {
        Some(tr!("Installing, do not switch the console off"))
    } else {
        None
    }
}

fn firmware_rows(s: &Settings, update: &FirmwareUpdate) -> Vec<SettingsRow> {
    let status = settings::firmware_status(s.system.firmware.as_deref());
    let (text, attention) = firmware_text(status, s);
    let installed = s.system.firmware.clone().unwrap_or_else(|| tr!("Unknown"));
    let mut rows = vec![
        row("firmware", &tr!("Installed"), installed),
        row("firmware-latest", &tr!("Latest known"), KNOWN_LATEST_FIRMWARE),
        row("firmware-status", &tr!("Status"), text).warn(attention),
    ];
    if let Some(text) = updater_text(update) {
        rows.push(row("firmware-updater", &tr!("Update in progress"), text).warn(true));
    }
    rows
}

fn system_rows(s: &Settings) -> Vec<SettingsRow> {
    let mut rows: Vec<SettingsRow> =
        s.system.name.iter().map(|name| row("console-name", &tr!("Console model"), name.as_str())).collect();
    rows.extend(s.system.build.iter().map(|(k, v)| row("", &build_shown(k), v.as_str()).advanced()));
    rows
}

fn recording_text(s: &Settings) -> (String, bool) {
    let r = &s.recording;
    match r.state {
        RecordState::Recording => (tr!("Recording, {time}", time = duration_text(r.time_ms / 1000)), true),
        RecordState::Paused => (tr!("Paused at {time}", time = duration_text(r.time_ms / 1000)), false),
        RecordState::Idle => (tr!("Not recording"), false),
        RecordState::Unavailable => (tr!("No storage to record to"), false),
        RecordState::Unknown(_) => (tr!("Recording state unknown"), false),
    }
}

fn link_label(link: Link) -> String {
    match link {
        Link::Wired => tr!("Ethernet"),
        Link::Wifi => tr!("Wi-Fi"),
        Link::Cellular => tr!("Cellular"),
    }
}

fn bluetooth_text(b: &Bluetooth) -> String {
    if !b.present {
        return tr!("Not reported");
    }
    let mut parts = vec![if b.connected { tr!("Device connected") } else { tr!("No device connected") }];
    if b.paired > 0 {
        parts.push(tr!("{count} paired", count = b.paired));
    }
    if b.visible {
        parts.push(tr!("visible to other devices"));
    }
    parts.join(", ")
}

fn network_rows(held: &Held, reveal: bool) -> Vec<SettingsRow> {
    let n = &held.network;
    if !n.present {
        return Vec::new();
    }
    let mut links = Vec::new();
    if n.wired_connected {
        links.push(tr!("Ethernet"));
    }
    if n.wifi_connected {
        links.push(tr!("Wi-Fi"));
    }
    if n.cellular_connected {
        links.push(tr!("Cellular"));
    }
    let mut rows = vec![if links.is_empty() {
        row("online", &tr!("Network"), tr!("Not connected to any network")).warn(true)
    } else {
        row("online", &tr!("Network"), tr!("Connected through {links}", links = links.join(", ")))
    }];
    rows.push(row(
        "ethernet",
        &tr!("Ethernet"),
        if n.wired_connected { tr!("Connected") } else { tr!("No cable") },
    ));
    let wifi = if !n.wifi_enabled {
        tr!("Off")
    } else if n.wifi_connected {
        tr!("Connected")
    } else if n.wifi_key_rejected {
        tr!("Wrong password")
    } else {
        tr!("On, not connected")
    };
    rows.push(row("wifi", &tr!("Wi-Fi"), wifi).warn(n.wifi_key_rejected));
    if n.wifi_enabled {
        let name = match (&held.wifi_name, reveal) {
            (Some(name), true) => name.as_str().to_string(),
            (None, true) => tr!("No network chosen"),
            (_, false) => tr!("Hidden"),
        };
        rows.push(row("wifi-name", &tr!("Wi-Fi network"), name));
    }
    if n.wifi_connected {
        rows.push(row("wifi-signal", &tr!("Wi-Fi signal"), tr!("Not sent by the console")).advanced());
    }
    if reveal {
        if held.addresses.is_empty() {
            rows.push(row("addresses", &tr!("IP address"), tr!("None assigned")));
        }
        for (i, a) in held.addresses.iter().enumerate() {
            let key = if i == 0 { "addresses" } else { "" };
            rows.push(row(key, &tr!("IP address, {link}", link = link_label(a.link)), a.ip.as_str()));
        }
    } else {
        rows.push(row("addresses", &tr!("IP addresses"), tr!("Hidden")));
    }
    rows.push(row("bluetooth", &tr!("Bluetooth"), bluetooth_text(&held.bluetooth)));
    if n.cellular_enabled || n.cellular_connected {
        rows.push(
            row(
                "cellular",
                &tr!("Cellular"),
                if n.cellular_connected { tr!("Connected") } else { tr!("On, not connected") },
            )
            .advanced(),
        );
    }
    rows
}

fn network_help(held: &Held) -> String {
    if !held.network.present {
        return String::new();
    }
    let mut parts = Vec::new();
    if let Some(help) = held.network.help() {
        parts.push(help.shown());
    }
    if let Some(help) = held.bluetooth.help() {
        parts.push(i18n::t(help));
    }
    parts.join("\n\n")
}

fn wireless_rows(held: &Held, reveal: bool) -> Vec<SettingsRow> {
    let mut rows = Vec::new();
    for (t, channel_mute) in &held.wireless {
        let n = t.index + 1;
        let presence = t.presence();
        let item = |name: &str, label: String, full: String, value: String| {
            row(&format!("wireless-{n}-{name}"), &label, value).full(full)
        };
        rows.push(
            row(&format!("wireless-{n}"), &tr!("Wireless {number}", number = n), presence.shown())
                .warn(presence == Presence::Away)
                .raw(match t.model {
                    TransmitterModel::None => tr!("Code {value}", value = t.model.code()),
                    model => tr!("Type {code}, probably {model}", code = model.code(), model = model.label()),
                })
                .group(),
        );
        let advice = presence.advice_shown();
        if !advice.is_empty() {
            rows.push(row("", "", advice));
        }
        if t.connected {
            let battery = t.battery_text().unwrap_or_else(|| tr!("Not reported"));
            rows.push(
                item("battery", tr!("Battery"), tr!("Battery, wireless {number}", number = n), battery)
                    .warn(t.battery_low()),
            );
            let muted = if t.muted_now(*channel_mute) { tr!("Muted") } else { tr!("Not muted") };
            rows.push(item("mute", tr!("Mute"), tr!("Mute, wireless {number}", number = n), muted));
            let recording = if t.recording == Some(true) { tr!("Recording") } else { tr!("Not recording") };
            rows.push(item(
                "recording",
                tr!("Recording"),
                tr!("Recording, wireless {number}", number = n),
                recording,
            ));
        }
        if t.connected && (t.signal_quality.is_some() || t.rssi.is_some()) {
            let quality = t.signal_quality.map_or_else(|| "-".to_string(), |q| q.to_string());
            let level = t.rssi.map_or_else(|| "-".to_string(), |r| r.to_string());
            rows.push(
                item(
                    "signal",
                    tr!("Signal"),
                    tr!("Signal, wireless {number}", number = n),
                    tr!("Quality {quality}, level {level}", quality = quality, level = level),
                )
                .raw(tr!("Figures given by the console itself, scale and unit not established"))
                .advanced(),
            );
        }
        if let Some(Some(serial)) = held.serials.get(t.index) {
            let shown = if reveal { serial.as_str().to_string() } else { tr!("Hidden") };
            rows.push(item(
                "serial",
                tr!("Serial number"),
                tr!("Serial number, wireless {number}", number = n),
                shown,
            ));
        }
    }
    rows
}

fn call_rows(held: &Held, reveal: bool) -> Vec<SettingsRow> {
    let c = &held.calls;
    if !c.present {
        return Vec::new();
    }
    let mut rows = Vec::new();
    if let Some(on) = c.hosting {
        let mut r =
            row("callme", &tr!("CallMe"), if on { tr!("Ready to host calls") } else { tr!("Hosting off") });
        if let Some(version) = &c.callme_version {
            r = r.raw(tr!("Version {version}, as sent by the console", version = version.as_str()));
        }
        rows.push(r);
    }
    for slot in &c.slots {
        let key = if slot.index == 0 { "call-slots" } else { "" };
        rows.push(
            row(key, &tr!("Line {number}", number = slot.index + 1), slot.state.shown())
                .warn(slot.state.is_busy())
                .raw(slot_raw(slot)),
        );
    }
    if !c.registrations.is_empty() {
        let ok = c.registrations.iter().filter(|r| **r).count();
        let text = match (ok, c.registrations.len()) {
            (0, _) => tr!("Not registered"),
            (n, t) if n == t => tr!("Registered"),
            (n, t) => tr!("{ok} of {total} registered", ok = n, total = t),
        };
        rows.push(row("sip", &tr!("SIP"), text));
    }
    if c.has_account {
        let account = match (&held.account, reveal) {
            (Some(a), true) => a.as_str().to_string(),
            _ => tr!("Hidden"),
        };
        rows.push(row("", &tr!("SIP account"), account));
    } else {
        rows.push(row("", &tr!("SIP account"), tr!("None")));
    }
    if let Some(name) = &c.unit_name {
        rows.push(row("", &tr!("Unit name"), name.as_str()));
    }
    if let Some(t) = &c.transport {
        rows.push(row("", &tr!("SIP transport"), t.as_str()).advanced());
    }
    if let Some(t) = c.remaining_call_time {
        rows.push(
            row("", &tr!("Call time left"), t.to_string())
                .raw(tr!("Unit not established, shown as the console sends it"))
                .advanced(),
        );
    }
    rows
}

fn slot_raw(slot: &settings::CallSlot) -> String {
    if !slot.state.is_busy() {
        return String::new();
    }
    let figure = |v: Option<f64>| v.map_or_else(|| "-".to_string(), |v| v.to_string());
    let mut raw = tr!(
        "Quality {quality}, jitter {jitter}, bitrate {bitrate}, packet loss {loss}, as sent by the console",
        quality = slot.quality.map_or_else(|| "-".to_string(), |q| q.to_string()),
        jitter = figure(slot.jitter),
        bitrate = figure(slot.bitrate),
        loss = figure(slot.packet_loss),
    );
    match slot.is_host {
        Some(true) => raw.push_str(&format!(". {}", tr!("Probably started on the console"))),
        Some(false) => raw.push_str(&format!(". {}", tr!("Probably started by the other party"))),
        None => {}
    }
    raw
}

fn sync_rows(b: &Behaviour) -> Vec<SettingsRow> {
    let mut rows = Vec::new();
    if let Some(state) = b.sync_state {
        let (text, raw) = match state {
            SyncState::Unknown(code) => (tr!("Unknown state"), tr!("Code {value}", value = code)),
            known => (known.shown(), tr!("Code {value}", value = known.code())),
        };
        rows.push(row("sync", &tr!("RØDECaster Sync"), text).raw(raw));
    }
    if let Some(model) = b.sync_device_model {
        let text = if model == -1 { tr!("No device paired") } else { tr!("A device is paired") };
        rows.push(row("", &tr!("Paired device"), text).raw(tr!("Code {value}", value = model)));
    }
    rows
}

fn audio_rows(s: &Settings) -> Vec<SettingsRow> {
    let a = &s.audio;
    let mut rows = Vec::new();
    if let Some(rate) = a.sample_rate {
        rows.push(
            row("", &tr!("Sample rate"), tr!("{rate} kHz", rate = i18n::decimal(rate / 1000.0, 1)))
                .advanced(),
        );
    }
    if let Some(v) = a.buffer_size {
        rows.push(row("", &tr!("Buffer size"), tr!("{count} samples", count = v)).advanced());
    }
    if let (Some(i), Some(o)) = (a.input_channels, a.output_channels) {
        rows.push(
            row("", &tr!("USB audio channels"), tr!("{inputs} in, {outputs} out", inputs = i, outputs = o))
                .advanced(),
        );
    }
    if let (Some(rate), Some(o)) = (a.sample_rate, a.output_latency) {
        let i = a.input_latency.unwrap_or(0);
        let ms = |samples: i64| samples as f64 * 1000.0 / rate;
        rows.push(
            row(
                "",
                &tr!("Latency"),
                tr!(
                    "{input} ms in, {output} ms out",
                    input = i18n::decimal(ms(i), 1),
                    output = i18n::decimal(ms(o), 1)
                ),
            )
            .advanced(),
        );
    }
    rows
}

fn volume_rows(s: &Settings) -> Vec<SettingsVolume> {
    s.volumes
        .iter()
        .map(|v| {
            let kind = VolumeKind::from_index(v.index);
            let name = match &v.name {
                Some(name) if name == kind.label() => kind.shown(),
                Some(name) => name.clone(),
                None => tr!("Volume {number}", number = v.index + 1),
            };
            let detail = if !v.inserted {
                tr!("Empty")
            } else if v.capacity > 0 {
                let mut text =
                    tr!("{free} free of {total}", free = size_text(v.free), total = size_text(v.capacity));
                if v.record_destination {
                    text.push_str(&tr!(", recording target"));
                }
                text
            } else {
                tr!("Inserted")
            };
            SettingsVolume {
                name: name.into(),
                detail: detail.into(),
                used: v.used_fraction(),
                inserted: v.inserted,
                destination: v.record_destination,
            }
        })
        .collect()
}

fn recording_rows(s: &Settings) -> Vec<SettingsRow> {
    let r = &s.recording;
    let mut rows = vec![row("", &tr!("Recordings on the console"), r.count.to_string()).advanced()];
    if r.total_duration > 0 {
        rows.push(row("", &tr!("Total duration"), duration_text(r.total_duration)).advanced());
    }
    if r.bytes_per_second > 0 {
        rows.push(
            row("", &tr!("Data rate"), tr!("{size}/s", size = size_text(r.bytes_per_second.unsigned_abs())))
                .advanced(),
        );
    }
    rows.extend(audio_rows(s));
    rows
}

fn refresh_held_rows(ui: &AppWindow) {
    let page = ui.global::<SettingsPage>();
    let reveal = page.get_reveal_names();
    let state = ui.state::<Held>();
    let held = state.borrow();
    set_rows(page.get_network_rows(), network_rows(&held, reveal), |m| page.set_network_rows(m));
    set_rows(page.get_calls_rows(), call_rows(&held, reveal), |m| page.set_calls_rows(m));
    let serials = page.get_reveal_serials();
    set_rows(page.get_wireless_rows(), wireless_rows(&held, serials), |m| page.set_wireless_rows(m));
    let help: SharedString = network_help(&held).into();
    if page.get_network_help() != help {
        page.set_network_help(help);
    }
}

pub fn apply(ui: &AppWindow, tree: &Node) {
    let page = ui.global::<SettingsPage>();
    let s = settings::read(tree);
    let b = settings::behaviour(tree);
    page.set_has_data(true);

    page.set_brightness_known(s.screen.brightness.is_some());
    page.set_brightness(to_percent(s.screen.brightness.unwrap_or(0)));
    page.set_auto_known(s.screen.auto_brightness.is_some());
    page.set_auto_brightness(s.screen.auto_brightness == Some(true));
    page.set_buttons_known(s.screen.inactive_buttons_brightness.is_some());
    page.set_buttons_brightness(to_percent(s.screen.inactive_buttons_brightness.unwrap_or(0)));
    page.set_active_known(s.screen.active_buttons_brightness.is_some());
    page.set_active_brightness(to_percent(s.screen.active_buttons_brightness.unwrap_or(0)));
    page.set_dim_known(s.screen.dim_after_seconds.is_some());
    let dim = s.screen.dim_after_seconds.unwrap_or(0);
    page.set_dim_text(duration_text(i64::from(dim)).into());
    page.set_dim_index(DIM_CHOICES.iter().position(|c| *c == dim).map_or(-1, |i| i as i32));
    set_rows(page.get_screen_rows(), screen_rows(&s), |m| page.set_screen_rows(m));

    page.set_clock_known(b.clock_24h.is_some());
    page.set_clock_24h(b.clock_24h == Some(true));
    page.set_clock_home_known(b.clock_on_home.is_some());
    page.set_clock_home(b.clock_on_home == Some(true));
    page.set_haptics_known(b.haptics.is_some());
    page.set_haptics(code_index(b.haptics.filter(|h| !matches!(h, Haptics::Unknown(_)))));
    page.set_meters_known(b.meters.is_some());
    page.set_meters(code_index(b.meters.filter(|m| !matches!(m, MeterMode::Unknown(_)))));
    page.set_record_known(b.record_button.is_some());
    page.set_record_button(code_index(b.record_button));
    page.set_midi_known(b.midi_control.is_some());
    page.set_midi_control(b.midi_control == Some(true));
    page.set_language_known(b.language.is_some());
    page.set_language(
        b.language.and_then(|l| Language::ALL.iter().position(|a| *a == l)).map_or(-1, |i| i as i32),
    );
    set_rows(page.get_behaviour_rows(), behaviour_rows(&b), |m| page.set_behaviour_rows(m));

    let (state, active) = recording_text(&s);
    page.set_recording_state(state.into());
    page.set_recording_active(active);
    set_rows(page.get_recording_rows(), recording_rows(&s), |m| page.set_recording_rows(m));
    set_rows(page.get_volumes(), volume_rows(&s), |m| page.set_volumes(m));

    page.set_network_known(s.network.present);
    page.set_network_warning(
        if s.network.wifi_key_rejected {
            tr!("The console reports a wrong Wi-Fi password.")
        } else {
            String::new()
        }
        .into(),
    );
    ui.state::<Held>().replace(Held {
        network: s.network,
        bluetooth: s.bluetooth,
        calls: settings::calls(tree),
        addresses: settings::revealed_addresses(tree),
        wifi_name: settings::revealed_wifi_name(tree),
        account: settings::revealed_account(tree),
        wireless: wireless::transmitters(tree)
            .into_iter()
            .map(|t| {
                let mute = wireless::mute_for(tree, &t);
                (t, mute)
            })
            .collect(),
        serials: wireless::revealed_serials(tree),
    });
    page.set_wireless_known(tree.find("RADIO").is_some());
    refresh_held_rows(ui);
    set_rows(page.get_sync_rows(), sync_rows(&b), |m| page.set_sync_rows(m));

    let update = settings::firmware_update(tree);
    page.set_firmware_attention(s.system.update_available);
    page.set_updater_app_available(cfg!(any(target_os = "windows", target_os = "macos")));
    set_rows(page.get_firmware_rows(), firmware_rows(&s, &update), |m| page.set_firmware_rows(m));
    set_rows(page.get_system_rows(), system_rows(&s), |m| page.set_system_rows(m));
    undo::chrome(ui);
}

/// Forgets the steps of the history: they were about the console that was connected.
pub fn forget(ui: &AppWindow) {
    undo::forget(ui);
}

pub fn open_url(url: &str) {
    if let Err(e) = crate::platform::open(url.as_ref()) {
        eprintln!("could not open {url}: {e}");
    }
}

fn hits(query: &str) -> Vec<SearchHit> {
    settings_index::search(query, true)
        .into_iter()
        .map(|h| SearchHit {
            key: h.entry.key.into(),
            name: i18n::t(h.entry.name).into(),
            section: h.entry.section.title().into(),
            section_index: h.entry.section as i32,
            console: h.entry.section.is_console(),
        })
        .collect()
}

/// Writes again, in the language in force, the choices that Rust names.
pub fn retext(ui: &AppWindow) {
    ui.global::<SettingsPage>().set_dim_choices(ModelRc::new(VecModel::from(dim_choices())));
}

pub fn wire(ui: &AppWindow, edit: Editor) {
    let page = ui.global::<SettingsPage>();
    retext(ui);
    page.set_haptics_choices(ModelRc::new(VecModel::from(labels::<Haptics>())));
    page.set_meters_choices(ModelRc::new(VecModel::from(labels::<MeterMode>())));
    page.set_record_choices(ModelRc::new(VecModel::from(labels::<RecordButton>())));
    page.set_language_choices(ModelRc::new(VecModel::from(language_choices())));
    page.set_brightness_minimum(to_percent(MIN_SCREEN_BRIGHTNESS));
    debug_assert_eq!(Section::ALL.len(), 21);

    let weak = ui.as_weak();
    page.on_query_changed(move |query| {
        if let Some(ui) = weak.upgrade() {
            ui.global::<SettingsPage>().set_hits(ModelRc::new(VecModel::from(hits(&query))));
        }
    });
    let weak = ui.as_weak();
    page.on_open_setting(move |key| {
        if let Some(ui) = weak.upgrade()
            && let Some(entry) = settings_index::find(&key)
        {
            let page = ui.global::<SettingsPage>();
            page.set_query(SharedString::new());
            page.set_section(entry.section as i32);
            page.set_highlight(key);
        }
    });

    let rec = Recorder::new(ui, &edit);
    let (weak, history_edit) = (ui.as_weak(), edit.clone());
    page.on_undo({
        let weak = weak.clone();
        let edit = history_edit.clone();
        move || {
            if let Some(ui) = weak.upgrade() {
                undo::step(&ui, &edit, true);
            }
        }
    });
    page.on_redo({
        let weak = weak.clone();
        move || {
            if let Some(ui) = weak.upgrade() {
                undo::step(&ui, &history_edit, false);
            }
        }
    });

    let send = rec.clone();
    page.on_brightness_changed(move |percent| {
        let raw = from_percent(percent).max(MIN_SCREEN_BRIGHTNESS);
        send.send("brightness", tr!("Screen brightness"), move |tree| {
            settings::screen_brightness_writes(tree, raw)
        });
        if let Some(ui) = weak.upgrade() {
            ui.global::<SettingsPage>().set_brightness(to_percent(raw));
        }
    });

    let weak = ui.as_weak();
    let send = rec.clone();
    page.on_auto_brightness_toggled(move |on| {
        send.send("auto-brightness", tr!("Automatic brightness"), move |tree| {
            settings::auto_brightness_write(tree, on).into_iter().collect()
        });
        if let Some(ui) = weak.upgrade() {
            ui.global::<SettingsPage>().set_auto_brightness(on);
        }
    });

    let weak = ui.as_weak();
    let send = rec.clone();
    page.on_buttons_brightness_changed(move |percent| {
        let raw = from_percent(percent);
        send.send("unlit-keys", tr!("Unlit keys brightness"), move |tree| {
            settings::inactive_buttons_write(tree, raw).into_iter().collect()
        });
        if let Some(ui) = weak.upgrade() {
            ui.global::<SettingsPage>().set_buttons_brightness(to_percent(raw.max(MIN_SCREEN_BRIGHTNESS)));
        }
    });

    let weak = ui.as_weak();
    let send = rec.clone();
    page.on_active_brightness_changed(move |percent| {
        let raw = from_percent(percent);
        send.send("lit-keys", tr!("Lit keys brightness"), move |tree| {
            settings::active_buttons_write(tree, raw).into_iter().collect()
        });
        if let Some(ui) = weak.upgrade() {
            ui.global::<SettingsPage>().set_active_brightness(to_percent(raw.max(MIN_SCREEN_BRIGHTNESS)));
        }
    });

    let weak = ui.as_weak();
    let send = rec.clone();
    page.on_dim_selected(move |index| {
        let Some(seconds) = usize::try_from(index).ok().and_then(|i| DIM_CHOICES.get(i)).copied() else {
            return;
        };
        send.send("dim", tr!("Dim the screen after"), move |tree| {
            settings::dim_timer_write(tree, seconds).into_iter().collect()
        });
        if let Some(ui) = weak.upgrade() {
            let page = ui.global::<SettingsPage>();
            page.set_dim_index(index);
            page.set_dim_text(duration_text(i64::from(seconds)).into());
        }
    });

    let weak = ui.as_weak();
    let send = rec.clone();
    page.on_haptics_selected(move |index| {
        let Some(choice) = code_at::<Haptics>(index) else { return };
        send.send("haptics", tr!("Haptic feedback"), move |tree| {
            settings::haptics_write(tree, choice).into_iter().collect()
        });
        if let Some(ui) = weak.upgrade() {
            ui.global::<SettingsPage>().set_haptics(index);
        }
    });

    let weak = ui.as_weak();
    let send = rec.clone();
    page.on_meters_selected(move |index| {
        let Some(choice) = code_at::<MeterMode>(index) else { return };
        send.send("meters", tr!("Meters on the console screen"), move |tree| {
            settings::meter_mode_write(tree, choice).into_iter().collect()
        });
        if let Some(ui) = weak.upgrade() {
            ui.global::<SettingsPage>().set_meters(index);
        }
    });

    let weak = ui.as_weak();
    let send = rec.clone();
    page.on_record_selected(move |index| {
        let Some(choice) = code_at::<RecordButton>(index) else { return };
        send.send("record-key", tr!("Record key"), move |tree| {
            settings::record_button_setting_write(tree, choice).into_iter().collect()
        });
        if let Some(ui) = weak.upgrade() {
            ui.global::<SettingsPage>().set_record_button(index);
        }
    });

    let weak = ui.as_weak();
    let send = rec.clone();
    page.on_midi_control_toggled(move |on| {
        send.send("midi-control", tr!("MIDI control"), move |tree| {
            settings::midi_control_write(tree, on).into_iter().collect()
        });
        if let Some(ui) = weak.upgrade() {
            ui.global::<SettingsPage>().set_midi_control(on);
        }
    });

    let (weak, send) = (ui.as_weak(), rec.clone());
    page.on_clock_24h_selected(move |on| {
        let Some(ui) = weak.upgrade() else { return };
        if !ui.global::<UnderTest>().get_clock_display() {
            return;
        }
        send.send("clock-format", tr!("Clock format"), move |tree| {
            settings::clock_24h_write(tree, on).into_iter().collect()
        });
        ui.global::<SettingsPage>().set_clock_24h(on);
    });

    let (weak, send) = (ui.as_weak(), rec.clone());
    page.on_clock_home_toggled(move |on| {
        let Some(ui) = weak.upgrade() else { return };
        if !ui.global::<UnderTest>().get_clock_display() {
            return;
        }
        send.send("clock-home", tr!("Clock on the home screen"), move |tree| {
            settings::clock_on_home_write(tree, on).into_iter().collect()
        });
        ui.global::<SettingsPage>().set_clock_home(on);
    });

    let weak = ui.as_weak();
    page.on_language_selected(move |index| {
        let Some(language) = usize::try_from(index).ok().and_then(|i| Language::ALL.get(i)).copied() else {
            return;
        };
        rec.send("language", tr!("Language of the console"), move |tree| {
            settings::language_write(tree, language).into_iter().collect()
        });
        if let Some(ui) = weak.upgrade() {
            ui.global::<SettingsPage>().set_language(index);
        }
    });

    let weak = ui.as_weak();
    page.on_reveal_toggled(move |_| {
        if let Some(ui) = weak.upgrade() {
            refresh_held_rows(&ui);
        }
    });

    let weak = ui.as_weak();
    page.on_reveal_serials_toggled(move |_| {
        if let Some(ui) = weak.upgrade() {
            refresh_held_rows(&ui);
        }
    });

    page.on_open_updater(|| open_url(UPDATER_URL));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percent_round_trips() {
        assert_eq!(to_percent(255), 100);
        assert_eq!(to_percent(0), 0);
        assert_eq!(to_percent(113), 44);
        assert_eq!(from_percent(100), 255);
        assert_eq!(to_percent(from_percent(37)), 37);
    }

    #[test]
    fn durations_and_sizes_read_well() {
        assert_eq!(duration_text(0), "off");
        assert_eq!(duration_text(30), "30 s");
        assert_eq!(duration_text(300), "5 min");
        assert_eq!(duration_text(3725), "1 h 02 min");
        assert_eq!(size_text(512), "512 B");
        assert_eq!(build_label("MixerModulesGitSha"), "Mixer modules commit");
        assert_eq!(build_label("GuiVersion"), "GUI version");
        assert_eq!(size_text(5_277_638_656), "5.3 GB");
    }
}
