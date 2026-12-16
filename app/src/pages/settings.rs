use std::cell::RefCell;

use opencaster_device::Coded;
use opencaster_device::recordings::RecordButton;
use opencaster_device::settings::{
    self, Address, Behaviour, Bluetooth, Calls, DIM_CHOICES, FirmwareStatus, FirmwareUpdate, Haptics,
    KNOWN_LATEST_FIRMWARE, Language, Link, MAX_BRIGHTNESS, MIN_SCREEN_BRIGHTNESS, MeterMode, Network,
    RecordState, Revealed, Settings, SyncState, TransferMode, UPDATER_URL,
};
use opencaster_protocol::Node;
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};

use crate::pages::Editor;
use crate::pages::settings_index::{self, Section};
use crate::{AppWindow, SearchHit, SettingsPage, SettingsRow, SettingsVolume};

/// What the user may ask to see. It stays here, off the interface, until it is asked for.
#[derive(Default)]
struct Held {
    network: Network,
    bluetooth: Bluetooth,
    calls: Calls,
    addresses: Vec<Address>,
    wifi_name: Option<Revealed>,
    account: Option<Revealed>,
}

thread_local! {
    static HELD: RefCell<Held> = RefCell::new(Held::default());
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
        s if s <= 0 => "off".into(),
        s if s < 60 => format!("{s} s"),
        s if s < 3600 && s % 60 == 0 => format!("{} min", s / 60),
        s if s < 3600 => format!("{} min {} s", s / 60, s % 60),
        s => format!("{} h {:02} min", s / 3600, (s % 3600) / 60),
    }
}

pub fn size_text(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut v = bytes as f64;
    let mut unit = 0;
    while v >= 1000.0 && unit < UNITS.len() - 1 {
        v /= 1000.0;
        unit += 1;
    }
    if unit == 0 { format!("{bytes} B") } else { format!("{v:.1} {}", UNITS[unit]) }
}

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

fn dim_choices() -> Vec<SharedString> {
    DIM_CHOICES
        .iter()
        .map(|s| if *s == 0 { "Never".into() } else { duration_text(i64::from(*s)).into() })
        .collect()
}

fn labels<T: Coded>() -> Vec<SharedString> {
    T::known().iter().map(|c| c.label().into()).collect()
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
        warn: false,
        raw_only: false,
    }
}

trait RowExt {
    fn raw(self, raw: impl Into<SharedString>) -> Self;
    fn warn(self, warn: bool) -> Self;
    fn advanced(self) -> Self;
}

impl RowExt for SettingsRow {
    fn raw(mut self, raw: impl Into<SharedString>) -> Self {
        self.raw = raw.into();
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
}

fn set_rows<T: Clone + PartialEq + 'static>(current: ModelRc<T>, rows: Vec<T>, set: impl FnOnce(ModelRc<T>)) {
    let same = current.row_count() == rows.len()
        && rows.iter().enumerate().all(|(i, r)| current.row_data(i).as_ref() == Some(r));
    if !same {
        set(ModelRc::new(VecModel::from(rows)));
    }
}

fn locked(on: bool) -> &'static str {
    if on { "yes" } else { "no" }
}

fn yes_no(on: bool) -> &'static str {
    if on { "On" } else { "Off" }
}

fn screen_rows(s: &Settings) -> Vec<SettingsRow> {
    s.screen
        .theme
        .map(|t| {
            row("theme", "Theme of the screen", format!("Theme {}", t + 1))
                .raw(format!("themeId {t}, meaning not established"))
                .advanced()
        })
        .into_iter()
        .collect()
}

fn zone_row(zone: i64) -> SettingsRow {
    let value = if zone == CENTRAL_EUROPE {
        "Amsterdam, Berlin, Rome".to_string()
    } else {
        "Set on the console".to_string()
    };
    row("timezone", "Time zone", value).raw(format!("zone {zone} of {TIME_ZONES}, west to east"))
}

fn lock_row(b: &Behaviour) -> SettingsRow {
    let mut active = Vec::new();
    if b.buttons_locked == Some(true) {
        active.push("keys locked");
    }
    if b.headphones_silenced == Some(true) {
        active.push("headphones silenced");
    }
    if b.line_outputs_silenced == Some(true) {
        active.push("line outputs silenced");
    }
    let raw = format!(
        "keys locked {}, headphones silenced {}, line outputs silenced {}",
        b.buttons_locked.map_or("-", |v| locked(v)),
        b.headphones_silenced.map_or("-", |v| locked(v)),
        b.line_outputs_silenced.map_or("-", |v| locked(v)),
    );
    if active.is_empty() {
        row("locks", "Locks", "None").raw(raw).advanced()
    } else {
        let mut text = active.join(", ");
        text[..1].make_ascii_uppercase();
        row("locks", "Locks", text).raw(raw).warn(true)
    }
}

fn behaviour_rows(b: &Behaviour) -> Vec<SettingsRow> {
    let mut rows = Vec::new();
    if let Some(zone) = b.timezone {
        rows.push(zone_row(zone));
    }
    if let Some(on) = b.clock_24h {
        rows.push(
            row("clock", "Clock format", if on { "24 hours" } else { "12 hours" })
                .raw(format!("systemDateTime24h {on}, to be confirmed"))
                .advanced(),
        );
    }
    if let Some(mode) = b.transfer_mode {
        rows.push(
            row("usb-mode", "USB mode", mode.label())
                .raw(format!("transferModeType {}", mode.code()))
                .warn(mode != TransferMode::Normal),
        );
    }
    if b.buttons_locked.is_some() || b.headphones_silenced.is_some() || b.line_outputs_silenced.is_some() {
        rows.push(lock_row(b));
    }
    if let Some(on) = b.broadcast_meters {
        rows.push(
            row("meters-broadcast", "Meters sent to the computer", yes_no(on))
                .raw("broadcastMeters, likely, to be confirmed")
                .advanced(),
        );
    }
    if let Some(c) = b.selected_channel {
        rows.push(row("selected-channel", "Channel selected on the console", (c + 1).to_string()).advanced());
    }
    if let Some(on) = b.usb1_connected {
        rows.push(
            row("usb1", "Computer on USB 1", if on { "Connected" } else { "Not connected" }).advanced(),
        );
    }
    rows
}

fn firmware_text(status: FirmwareStatus, s: &Settings) -> (String, bool) {
    if s.system.update_available {
        let text = match &s.system.update_version {
            Some(v) => format!("Update {v} available"),
            None => "Update available".into(),
        };
        return (text, true);
    }
    match status {
        FirmwareStatus::UpToDate => ("Up to date".into(), false),
        FirmwareStatus::Older => ("A newer firmware exists".into(), true),
        FirmwareStatus::Newer => ("Newer than the latest known release".into(), false),
        FirmwareStatus::Unknown => ("Unknown".into(), false),
    }
}

fn updater_text(u: &FirmwareUpdate) -> Option<String> {
    if u.no_internet == Some(true) {
        Some("The console cannot reach the update server".into())
    } else if u.checking == Some(true) {
        Some("Checking for an update".into())
    } else if let Some(p) = u.download_progress.filter(|p| *p > 0.0 && *p < 100.0) {
        Some(format!("Downloading {p:.0} %"))
    } else if u.install_progress.is_some_and(|p| p == 5000) {
        Some("Installing, do not switch the console off".into())
    } else {
        None
    }
}

fn firmware_rows(s: &Settings, update: &FirmwareUpdate) -> Vec<SettingsRow> {
    let status = settings::firmware_status(s.system.firmware.as_deref());
    let (text, attention) = firmware_text(status, s);
    let installed = s.system.firmware.clone().unwrap_or_else(|| "Unknown".into());
    let mut rows = vec![
        row("firmware", "Installed", installed),
        row("firmware-latest", "Latest known", KNOWN_LATEST_FIRMWARE),
        row("firmware-status", "Status", text).warn(attention),
    ];
    if let Some(text) = updater_text(update) {
        rows.push(row("firmware-updater", "Update in progress", text).warn(true));
    }
    rows
}

fn system_rows(s: &Settings) -> Vec<SettingsRow> {
    let mut rows: Vec<SettingsRow> =
        s.system.name.iter().map(|name| row("console-name", "Console name", name.as_str())).collect();
    rows.extend(s.system.build.iter().map(|(k, v)| row("", &build_label(k), v.as_str()).advanced()));
    rows
}

fn recording_text(s: &Settings) -> (String, bool) {
    let r = &s.recording;
    match r.state {
        RecordState::Recording => (format!("Recording, {}", duration_text(r.time_ms / 1000)), true),
        RecordState::Paused => (format!("Paused at {}", duration_text(r.time_ms / 1000)), false),
        RecordState::Idle => ("Not recording".into(), false),
        RecordState::Unavailable => ("No storage to record to".into(), false),
        RecordState::Unknown(_) => ("Recording state unknown".into(), false),
    }
}

fn link_label(link: Link) -> &'static str {
    match link {
        Link::Wired => "Ethernet",
        Link::Wifi => "Wi-Fi",
        Link::Cellular => "Cellular",
    }
}

fn bluetooth_text(b: &Bluetooth) -> String {
    if !b.present {
        return "Not reported".into();
    }
    let mut parts = vec![if b.connected { "Device connected" } else { "No device connected" }.to_string()];
    if b.paired > 0 {
        parts.push(format!("{} paired", b.paired));
    }
    if b.visible {
        parts.push("visible to other devices".into());
    }
    parts.join(", ")
}

fn network_rows(held: &Held, reveal: bool) -> Vec<SettingsRow> {
    let n = &held.network;
    if !n.present {
        return Vec::new();
    }
    let mut rows = vec![
        row("ethernet", "Ethernet", if n.wired_connected { "Connected" } else { "No cable" })
            .raw(format!("wiredConnected {}", n.wired_connected)),
    ];
    let wifi = if !n.wifi_enabled {
        "Off"
    } else if n.wifi_connected {
        "Connected"
    } else if n.wifi_key_rejected {
        "Wrong password"
    } else {
        "On, not connected"
    };
    rows.push(row("wifi", "Wi-Fi", wifi).raw(format!("wifi {}", n.wifi_enabled)).warn(n.wifi_key_rejected));
    if n.wifi_enabled {
        let name = match (&held.wifi_name, reveal) {
            (Some(name), true) => name.as_str().to_string(),
            (None, true) => "No network chosen".into(),
            (_, false) => "Hidden".into(),
        };
        rows.push(row("wifi-name", "Wi-Fi network", name));
    }
    if reveal {
        if held.addresses.is_empty() {
            rows.push(row("addresses", "IP address", "None assigned"));
        }
        for (i, a) in held.addresses.iter().enumerate() {
            let key = if i == 0 { "addresses" } else { "" };
            rows.push(row(key, &format!("IP address, {}", link_label(a.link)), a.ip.as_str()));
        }
    } else {
        rows.push(row("addresses", "IP addresses", "Hidden"));
    }
    rows.push(row("bluetooth", "Bluetooth", bluetooth_text(&held.bluetooth)));
    if n.cellular_enabled || n.cellular_connected {
        rows.push(
            row("cellular", "Cellular", if n.cellular_connected { "Connected" } else { "On, not connected" })
                .advanced(),
        );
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
        let mut r = row("callme", "CallMe", if on { "Ready to host calls" } else { "Hosting off" })
            .raw(format!("sipCallHostingEnabled {on}"));
        if let Some(version) = &c.callme_version {
            r.raw = format!("{}, version {version}", r.raw).into();
        }
        rows.push(r);
    }
    for slot in &c.slots {
        let key = if slot.index == 0 { "call-slots" } else { "" };
        rows.push(
            row(key, &format!("Line {}", slot.index + 1), slot.state.label())
                .warn(slot.state.is_busy())
                .raw(format!("slot {}", slot.index)),
        );
    }
    if !c.registrations.is_empty() {
        let ok = c.registrations.iter().filter(|r| **r).count();
        let text = match (ok, c.registrations.len()) {
            (0, _) => "Not registered".to_string(),
            (n, t) if n == t => "Registered".to_string(),
            (n, t) => format!("{n} of {t} registered"),
        };
        rows.push(row("sip", "SIP", text));
    }
    if c.has_account {
        let account = match (&held.account, reveal) {
            (Some(a), true) => a.as_str().to_string(),
            _ => "Hidden".into(),
        };
        rows.push(row("", "SIP account", account));
    }
    if let Some(name) = &c.unit_name {
        rows.push(row("", "Unit name", name.as_str()));
    }
    if let Some(t) = &c.transport {
        rows.push(row("", "SIP transport", t.as_str()).advanced());
    }
    if let Some(t) = c.remaining_call_time {
        rows.push(
            row("", "Call time left", t.to_string()).raw("sipRemainingCalltime, unit unknown").advanced(),
        );
    }
    rows
}

fn sync_rows(b: &Behaviour) -> Vec<SettingsRow> {
    let mut rows = Vec::new();
    if let Some(state) = b.sync_state {
        let (text, raw) = match state {
            SyncState::Unknown(code) => ("Unknown state".to_string(), format!("rcSyncState {code}")),
            known => (known.label().to_string(), format!("rcSyncState {}", known.code())),
        };
        rows.push(row("sync", "RØDECaster Sync", text).raw(raw));
    }
    if let Some(model) = b.sync_device_model {
        let text =
            if model == -1 { "No device paired".to_string() } else { "A device is paired".to_string() };
        rows.push(row("", "Paired device", text).raw(format!("rcSyncDeviceModel {model}")));
    }
    rows
}

fn audio_rows(s: &Settings) -> Vec<SettingsRow> {
    let a = &s.audio;
    let mut rows = Vec::new();
    if let Some(rate) = a.sample_rate {
        rows.push(row("", "Sample rate", format!("{:.1} kHz", rate / 1000.0)).advanced());
    }
    if let Some(v) = a.buffer_size {
        rows.push(row("", "Buffer size", format!("{v} samples")).advanced());
    }
    if let (Some(i), Some(o)) = (a.input_channels, a.output_channels) {
        rows.push(row("", "USB audio channels", format!("{i} in, {o} out")).advanced());
    }
    if let (Some(rate), Some(o)) = (a.sample_rate, a.output_latency) {
        let i = a.input_latency.unwrap_or(0);
        let ms = |samples: i64| samples as f64 * 1000.0 / rate;
        rows.push(row("", "Latency", format!("{:.1} ms in, {:.1} ms out", ms(i), ms(o))).advanced());
    }
    rows
}

fn volume_rows(s: &Settings) -> Vec<SettingsVolume> {
    s.volumes
        .iter()
        .map(|v| {
            let name = v.name.clone().unwrap_or_else(|| format!("Volume {}", v.index + 1));
            let detail = if !v.inserted {
                "Empty".to_string()
            } else if v.capacity > 0 {
                let mut text = format!("{} free of {}", size_text(v.free), size_text(v.capacity));
                if v.record_destination {
                    text.push_str(", recording target");
                }
                text
            } else {
                "Inserted".to_string()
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
    let mut rows = vec![row("", "Recordings on the console", r.count.to_string()).advanced()];
    if r.total_duration > 0 {
        rows.push(row("", "Total duration", duration_text(r.total_duration)).advanced());
    }
    if r.bytes_per_second > 0 {
        rows.push(
            row("", "Data rate", format!("{}/s", size_text(r.bytes_per_second.unsigned_abs()))).advanced(),
        );
    }
    rows.extend(audio_rows(s));
    rows
}

fn refresh_held_rows(page: &SettingsPage) {
    let reveal = page.get_reveal_names();
    HELD.with_borrow(|held| {
        set_rows(page.get_network_rows(), network_rows(held, reveal), |m| page.set_network_rows(m));
        set_rows(page.get_calls_rows(), call_rows(held, reveal), |m| page.set_calls_rows(m));
    });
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
        if s.network.wifi_key_rejected { "The console reports a wrong Wi-Fi password." } else { "" }.into(),
    );
    HELD.with_borrow_mut(|held| {
        *held = Held {
            network: s.network,
            bluetooth: s.bluetooth,
            calls: settings::calls(tree),
            addresses: settings::revealed_addresses(tree),
            wifi_name: settings::revealed_wifi_name(tree),
            account: settings::revealed_account(tree),
        };
    });
    refresh_held_rows(&page);
    set_rows(page.get_sync_rows(), sync_rows(&b), |m| page.set_sync_rows(m));

    let update = settings::firmware_update(tree);
    page.set_firmware_attention(s.system.update_available);
    set_rows(page.get_firmware_rows(), firmware_rows(&s, &update), |m| page.set_firmware_rows(m));
    set_rows(page.get_system_rows(), system_rows(&s), |m| page.set_system_rows(m));
}

pub fn open_url(url: &str) {
    let opener = if cfg!(target_os = "windows") {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    if let Err(e) = std::process::Command::new(opener).arg(url).spawn() {
        eprintln!("could not open {url}: {e}");
    }
}

fn hits(query: &str) -> Vec<SearchHit> {
    settings_index::search(query, true)
        .into_iter()
        .map(|h| SearchHit {
            key: h.entry.key.into(),
            name: h.entry.name.into(),
            section: h.entry.section.name().into(),
            section_index: h.entry.section as i32,
            console: h.entry.section.is_console(),
        })
        .collect()
}

pub fn wire(ui: &AppWindow, edit: Editor) {
    let page = ui.global::<SettingsPage>();
    page.set_dim_choices(ModelRc::new(VecModel::from(dim_choices())));
    page.set_haptics_choices(ModelRc::new(VecModel::from(labels::<Haptics>())));
    page.set_meters_choices(ModelRc::new(VecModel::from(labels::<MeterMode>())));
    page.set_record_choices(ModelRc::new(VecModel::from(labels::<RecordButton>())));
    page.set_language_choices(ModelRc::new(VecModel::from(language_choices())));
    page.set_brightness_minimum(to_percent(MIN_SCREEN_BRIGHTNESS));
    debug_assert_eq!(Section::ALL.len(), 15);

    let weak = ui.as_weak();
    page.on_query_changed(move |query| {
        if let Some(ui) = weak.upgrade() {
            ui.global::<SettingsPage>().set_hits(ModelRc::new(VecModel::from(hits(&query))));
        }
    });

    let weak = ui.as_weak();
    let send = edit.clone();
    page.on_brightness_changed(move |percent| {
        let raw = from_percent(percent).max(MIN_SCREEN_BRIGHTNESS);
        send(Box::new(move |tree| settings::screen_brightness_writes(tree, raw)));
        if let Some(ui) = weak.upgrade() {
            ui.global::<SettingsPage>().set_brightness(to_percent(raw));
        }
    });

    let weak = ui.as_weak();
    let send = edit.clone();
    page.on_auto_brightness_toggled(move |on| {
        send(Box::new(move |tree| settings::auto_brightness_write(tree, on).into_iter().collect()));
        if let Some(ui) = weak.upgrade() {
            ui.global::<SettingsPage>().set_auto_brightness(on);
        }
    });

    let weak = ui.as_weak();
    let send = edit.clone();
    page.on_buttons_brightness_changed(move |percent| {
        let raw = from_percent(percent);
        send(Box::new(move |tree| settings::inactive_buttons_write(tree, raw).into_iter().collect()));
        if let Some(ui) = weak.upgrade() {
            ui.global::<SettingsPage>().set_buttons_brightness(to_percent(raw.max(MIN_SCREEN_BRIGHTNESS)));
        }
    });

    let weak = ui.as_weak();
    let send = edit.clone();
    page.on_active_brightness_changed(move |percent| {
        let raw = from_percent(percent);
        send(Box::new(move |tree| settings::active_buttons_write(tree, raw).into_iter().collect()));
        if let Some(ui) = weak.upgrade() {
            ui.global::<SettingsPage>().set_active_brightness(to_percent(raw.max(MIN_SCREEN_BRIGHTNESS)));
        }
    });

    let weak = ui.as_weak();
    let send = edit.clone();
    page.on_dim_selected(move |index| {
        let Some(seconds) = usize::try_from(index).ok().and_then(|i| DIM_CHOICES.get(i)).copied() else {
            return;
        };
        send(Box::new(move |tree| settings::dim_timer_write(tree, seconds).into_iter().collect()));
        if let Some(ui) = weak.upgrade() {
            let page = ui.global::<SettingsPage>();
            page.set_dim_index(index);
            page.set_dim_text(duration_text(i64::from(seconds)).into());
        }
    });

    let weak = ui.as_weak();
    let send = edit.clone();
    page.on_haptics_selected(move |index| {
        let Some(choice) = code_at::<Haptics>(index) else { return };
        send(Box::new(move |tree| settings::haptics_write(tree, choice).into_iter().collect()));
        if let Some(ui) = weak.upgrade() {
            ui.global::<SettingsPage>().set_haptics(index);
        }
    });

    let weak = ui.as_weak();
    let send = edit.clone();
    page.on_meters_selected(move |index| {
        let Some(choice) = code_at::<MeterMode>(index) else { return };
        send(Box::new(move |tree| settings::meter_mode_write(tree, choice).into_iter().collect()));
        if let Some(ui) = weak.upgrade() {
            ui.global::<SettingsPage>().set_meters(index);
        }
    });

    let weak = ui.as_weak();
    let send = edit.clone();
    page.on_record_selected(move |index| {
        let Some(choice) = code_at::<RecordButton>(index) else { return };
        send(Box::new(move |tree| settings::record_button_setting_write(tree, choice).into_iter().collect()));
        if let Some(ui) = weak.upgrade() {
            ui.global::<SettingsPage>().set_record_button(index);
        }
    });

    let weak = ui.as_weak();
    let send = edit.clone();
    page.on_midi_control_toggled(move |on| {
        send(Box::new(move |tree| settings::midi_control_write(tree, on).into_iter().collect()));
        if let Some(ui) = weak.upgrade() {
            ui.global::<SettingsPage>().set_midi_control(on);
        }
    });

    let weak = ui.as_weak();
    page.on_language_selected(move |index| {
        let Some(language) = usize::try_from(index).ok().and_then(|i| Language::ALL.get(i)).copied() else {
            return;
        };
        edit(Box::new(move |tree| settings::language_write(tree, language).into_iter().collect()));
        if let Some(ui) = weak.upgrade() {
            ui.global::<SettingsPage>().set_language(index);
        }
    });

    let weak = ui.as_weak();
    page.on_reveal_toggled(move |_| {
        if let Some(ui) = weak.upgrade() {
            refresh_held_rows(&ui.global::<SettingsPage>());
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
