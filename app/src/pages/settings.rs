use std::cell::RefCell;

use opencaster_device::settings::{
    self, Address, DIM_CHOICES, FirmwareStatus, KNOWN_LATEST_FIRMWARE, Link, MAX_BRIGHTNESS,
    MIN_SCREEN_BRIGHTNESS, RecordState, Settings, THEME_COUNT, UPDATER_URL,
};
use opencaster_protocol::Node;
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};

use crate::pages::Editor;
use crate::{AppWindow, SettingsPage, SettingsRow, SettingsVolume};

thread_local! {
    static ADDRESSES: RefCell<Vec<Address>> = const { RefCell::new(Vec::new()) };
}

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

fn row(label: &str, value: impl Into<SharedString>) -> SettingsRow {
    SettingsRow { label: label.into(), value: value.into() }
}

fn set_rows<T: Clone + PartialEq + 'static>(current: ModelRc<T>, rows: Vec<T>, set: impl FnOnce(ModelRc<T>)) {
    let same = current.row_count() == rows.len()
        && rows.iter().enumerate().all(|(i, r)| current.row_data(i).as_ref() == Some(r));
    if !same {
        set(ModelRc::new(VecModel::from(rows)));
    }
}

fn dim_choices() -> Vec<SharedString> {
    DIM_CHOICES.iter().map(|s| duration_text(i64::from(*s)).into()).collect()
}

fn theme_choices() -> Vec<SharedString> {
    (1..=THEME_COUNT).map(|i| format!("Theme {i}").into()).collect()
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

fn network_text(s: &Settings) -> (String, bool, String) {
    let n = &s.network;
    let mut links = Vec::new();
    if n.wired_connected {
        links.push("Ethernet");
    }
    if n.wifi_connected {
        links.push("Wi-Fi");
    }
    if n.cellular_connected {
        links.push("cellular");
    }
    let state = if !links.is_empty() {
        format!("Connected ({})", links.join(", "))
    } else if n.wifi_enabled {
        "Wi-Fi on, not connected".into()
    } else {
        "Not connected".into()
    };
    let warning = if n.wifi_key_rejected { "The console reports a wrong Wi-Fi password." } else { "" };
    (state, n.connected(), warning.into())
}

fn bluetooth_text(s: &Settings) -> String {
    let b = &s.bluetooth;
    if !b.present {
        return "Unknown".into();
    }
    let mut parts = vec![if b.connected { "Device connected" } else { "No device connected" }.to_string()];
    if b.paired > 0 {
        parts.push(format!("{} paired", b.paired));
    }
    if b.visible {
        parts.push("visible".into());
    }
    parts.join(", ")
}

fn link_label(link: Link) -> &'static str {
    match link {
        Link::Wired => "Ethernet",
        Link::Wifi => "Wi-Fi",
        Link::Cellular => "Cellular",
    }
}

fn address_rows(reveal: bool) -> Vec<SettingsRow> {
    if !reveal {
        return Vec::new();
    }
    ADDRESSES.with_borrow(|a| a.iter().map(|a| row(link_label(a.link), a.ip.as_str())).collect())
}

fn audio_rows(s: &Settings) -> Vec<SettingsRow> {
    let a = &s.audio;
    let mut rows = Vec::new();
    if let Some(rate) = a.sample_rate {
        rows.push(row("Sample rate", format!("{:.1} kHz", rate / 1000.0)));
    }
    if let Some(v) = a.buffer_size {
        rows.push(row("Buffer size", format!("{v} samples")));
    }
    if let (Some(i), Some(o)) = (a.input_channels, a.output_channels) {
        rows.push(row("USB audio channels", format!("{i} in, {o} out")));
    }
    if let (Some(rate), Some(o)) = (a.sample_rate, a.output_latency) {
        let i = a.input_latency.unwrap_or(0);
        let ms = |samples: i64| samples as f64 * 1000.0 / rate;
        rows.push(row("Latency", format!("{:.1} ms in, {:.1} ms out", ms(i), ms(o))));
    }
    rows
}

fn system_rows(s: &Settings) -> Vec<SettingsRow> {
    s.system.name.iter().map(|name| row("Console name", name.as_str())).collect()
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
    let mut rows = vec![row("Recordings on the console", r.count.to_string())];
    if r.total_duration > 0 {
        rows.push(row("Total duration", duration_text(r.total_duration)));
    }
    if r.bytes_per_second > 0 {
        rows.push(row("Data rate", format!("{}/s", size_text(r.bytes_per_second.unsigned_abs()))));
    }
    rows
}

pub fn apply(ui: &AppWindow, tree: &Node) {
    let page = ui.global::<SettingsPage>();
    let s = settings::read(tree);
    page.set_has_data(true);

    page.set_brightness_known(s.screen.brightness.is_some());
    page.set_brightness(to_percent(s.screen.brightness.unwrap_or(0)));
    page.set_auto_brightness(if s.screen.auto_brightness == Some(true) {
        "on".into()
    } else {
        SharedString::new()
    });
    page.set_buttons_known(s.screen.inactive_buttons_brightness.is_some());
    page.set_buttons_brightness(to_percent(s.screen.inactive_buttons_brightness.unwrap_or(0)));
    page.set_dim_known(s.screen.dim_after_seconds.is_some());
    let dim = s.screen.dim_after_seconds.unwrap_or(0);
    page.set_dim_text(duration_text(i64::from(dim)).into());
    page.set_dim_index(DIM_CHOICES.iter().position(|c| *c == dim).map_or(-1, |i| i as i32));
    page.set_theme_known(s.screen.theme.is_some());
    page.set_theme(s.screen.theme.unwrap_or(-1));

    let status = settings::firmware_status(s.system.firmware.as_deref());
    let (firmware_status, attention) = firmware_text(status, &s);
    page.set_firmware(s.system.firmware.clone().unwrap_or_default().into());
    page.set_firmware_status(firmware_status.into());
    page.set_firmware_attention(attention);

    set_rows(page.get_system_rows(), system_rows(&s), |m| page.set_system_rows(m));
    let build: Vec<SettingsRow> =
        s.system.build.iter().map(|(k, v)| row(&build_label(k), v.as_str())).collect();
    set_rows(page.get_build_rows(), build, |m| page.set_build_rows(m));

    let (state, active) = recording_text(&s);
    page.set_recording_state(state.into());
    page.set_recording_active(active);
    set_rows(page.get_recording_rows(), recording_rows(&s), |m| page.set_recording_rows(m));
    set_rows(page.get_volumes(), volume_rows(&s), |m| page.set_volumes(m));

    page.set_network_known(s.network.present);
    let (network, connected, warning) = network_text(&s);
    page.set_network_state(network.into());
    page.set_network_connected(connected);
    page.set_network_warning(warning.into());
    page.set_bluetooth_state(bluetooth_text(&s).into());
    ADDRESSES.set(settings::revealed_addresses(tree));
    set_rows(page.get_addresses(), address_rows(page.get_reveal_addresses()), |m| page.set_addresses(m));

    set_rows(page.get_audio_rows(), audio_rows(&s), |m| page.set_audio_rows(m));
}

fn open_url(url: &str) {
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

pub fn wire(ui: &AppWindow, edit: Editor) {
    let page = ui.global::<SettingsPage>();
    page.set_dim_choices(ModelRc::new(VecModel::from(dim_choices())));
    page.set_theme_choices(ModelRc::new(VecModel::from(theme_choices())));
    page.set_firmware_latest(KNOWN_LATEST_FIRMWARE.into());
    page.set_brightness_minimum(to_percent(MIN_SCREEN_BRIGHTNESS));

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
    page.on_buttons_brightness_changed(move |percent| {
        let raw = from_percent(percent);
        send(Box::new(move |tree| settings::inactive_buttons_write(tree, raw).into_iter().collect()));
        if let Some(ui) = weak.upgrade() {
            ui.global::<SettingsPage>().set_buttons_brightness(to_percent(raw));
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
    page.on_theme_selected(move |theme| {
        if !(0..THEME_COUNT).contains(&theme) {
            return;
        }
        edit(Box::new(move |tree| settings::theme_write(tree, theme).into_iter().collect()));
        if let Some(ui) = weak.upgrade() {
            ui.global::<SettingsPage>().set_theme(theme);
        }
    });

    let weak = ui.as_weak();
    page.on_reveal_toggled(move |reveal| {
        if let Some(ui) = weak.upgrade() {
            ui.global::<SettingsPage>().set_addresses(ModelRc::new(VecModel::from(address_rows(reveal))));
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
