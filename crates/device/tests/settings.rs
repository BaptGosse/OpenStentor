use openstentor_device::is_sensitive;
use openstentor_device::settings::{self, FirmwareStatus, Link, RecordState};
use openstentor_protocol::{Change, Node, Value, decode};

fn with(name: &str, props: &[(&str, Value)]) -> Node {
    let mut n = Node::new(name);
    for (k, v) in props {
        n.set(k, v.clone());
    }
    n
}

fn s(v: &str) -> Value {
    Value::String(v.into())
}

fn console() -> Node {
    let mut root = Node::new("Rodecaster");
    let mut panel =
        with("PHYSICALINTERFACE", &[("onOffSw", Value::Int(1)), ("hwScreenBrightness", Value::Int(255))]);
    panel.children.push(Node::new("POT"));
    root.children.push(panel);
    root.children.push(with("RECBUTTON", &[("recButtonPressed", Value::Int(0))]));
    root.children.push(with(
        "RECORDER",
        &[
            ("recordState", Value::Int(3)),
            ("recordTimeMs", Value::Int(0)),
            ("requestRecordState", Value::Int(255)),
            ("recordBytesPerSecond", Value::Int(384_000)),
        ],
    ));
    root.children.push(with(
        "GUI",
        &[
            ("inactiveButtonsBrightness", Value::Int(113)),
            ("activeButtonsBrightness", Value::Int(255)),
            ("autoBrightness", Value::Int(0)),
            ("screenDimAfterSeconds", Value::Int(300)),
            ("screenBrightness", Value::Int(255)),
        ],
    ));
    let mut system = with(
        "SYSTEM",
        &[
            ("systemFirmwareVersion", s("1.7.7")),
            ("systemSerialNumber", s("XX0000000")),
            ("systemName", s("Test console")),
            ("appUpdateAvailable", Value::Bool(false)),
            ("osUpdateAvailable", Value::Bool(true)),
            ("updateVersion", s("1.8.0")),
        ],
    );
    for state in ["0|0|0|0|0", "0|0|0|0|0", "5277638656|5256900608|0|1|1"] {
        system.children.push(with(
            "STORAGEVOLUME",
            &[
                ("storageVolumeName", s("")),
                ("storageVolumeCapacity", Value::Int(0)),
                ("storageVolumeFree", Value::Int(0)),
                ("storageVolumeInserted", Value::Bool(false)),
                ("storageVolumeRecDestination", Value::Bool(true)),
                ("storageVolumeState", s(state)),
            ],
        ));
    }
    root.children.push(system);
    let mut network = with(
        "NETWORK",
        &[
            ("ipAddress", s("")),
            ("wifiIpAddress", s("198.51.100.7")),
            ("wifiGateway", s("198.51.100.1")),
            ("primaryDns", s("198.51.100.53")),
            ("wifi", Value::Bool(true)),
            ("wifiSSID", s("fake-network")),
            ("wifiPSK", s("fake-wifi-key")),
            ("wifiIncorrectPSK", Value::Bool(false)),
            ("wiredConnected", Value::Bool(false)),
            ("cellEnabled", Value::Bool(false)),
            ("btVisible", Value::Bool(true)),
            ("btConnectedAddress", s("00:11:22:33:44:55")),
            ("btConnectedType", Value::Int(3)),
            ("btPairedNumber1", s("00:11:22:33:44:55")),
            ("btPairedNumber2", s("")),
        ],
    );
    network.children.push(with("WIFISCANRESULT", &[("wifiScanResultSSID", s("neighbour"))]));
    root.children.push(network);
    root.children.push(with(
        "AUDIO",
        &[
            ("audioSampleRate", Value::Double(48000.0)),
            ("audioInputChannels", Value::Int(0)),
            ("audioOutputChannels", Value::Int(2)),
            ("audioBufferSize", Value::Int(112)),
            ("audioInputLatency", Value::Int(0)),
            ("audioOuputLatency", Value::Int(224)),
        ],
    ));
    root.children.push(with(
        "RECORDINGS",
        &[("recordingTotalCount", Value::Int(4)), ("recordingTotalDuration", Value::Int(3600))],
    ));
    root.children
        .push(with("BUILD", &[("buildMixerVersion", s("95eed838")), ("buildGuiVersion", s("1753a803"))]));
    root.children.push(with("THEME", &[("themeId", Value::Int(0))]));
    root
}

const FAKE_SECRETS: &[&str] =
    &["XX0000000", "198.51.100", "fake-network", "fake-wifi-key", "00:11:22", "neighbour"];

#[test]
fn reads_the_real_layout() {
    let tree = console();
    let all = settings::read(&tree);
    assert_eq!(all.screen.brightness, Some(255));
    assert_eq!(all.screen.inactive_buttons_brightness, Some(113));
    assert_eq!(all.screen.theme, Some(0));
    assert_eq!(all.system.name.as_deref(), Some("Test console"));
    assert!(all.system.update_available);
    assert_eq!(all.system.update_version.as_deref(), Some("1.8.0"));
    assert_eq!(all.system.build.len(), 2);
    assert_eq!(all.system.build[0], ("MixerVersion".to_string(), "95eed838".to_string()));
    assert_eq!(all.volumes.len(), 3);
    assert!(!all.volumes[0].inserted);
    assert!(all.volumes[2].inserted);
    assert_eq!(all.volumes[2].capacity, 5_277_638_656);
    assert_eq!(all.recording.state, RecordState::Unavailable);
    assert_eq!(all.recording.count, 4);
    assert_eq!(all.audio.output_latency, Some(224));
    assert!(all.network.wifi_connected && !all.network.wired_connected);
    assert!(all.bluetooth.connected && all.bluetooth.visible);
    assert_eq!(all.bluetooth.paired, 1);
    assert_eq!(settings::firmware_status(all.system.firmware.as_deref()), FirmwareStatus::UpToDate);
}

#[test]
fn reads_never_carry_secrets() {
    let tree = console();
    let text = format!(
        "{:?}{:?}{:?}",
        settings::read(&tree),
        settings::revealed_addresses(&tree),
        settings::network(&tree)
    );
    for secret in FAKE_SECRETS {
        assert!(!text.contains(secret), "a fake secret leaked");
    }
    let addresses = settings::revealed_addresses(&tree);
    assert_eq!(addresses.len(), 1);
    assert_eq!(addresses[0].link, Link::Wifi);
    assert_eq!(addresses[0].ip, "198.51.100.7");
}

#[test]
fn writes_only_touch_screen_and_theme() {
    let tree = console();
    let mut writes = settings::screen_brightness_writes(&tree, 128);
    writes.extend(settings::dim_timer_write(&tree, 70));
    writes.extend(settings::inactive_buttons_write(&tree, -4));
    writes.extend(settings::theme_write(&tree, 1));
    writes.extend(settings::theme_write(&tree, -1));
    let allowed = [
        "hwScreenBrightness",
        "screenBrightness",
        "screenDimAfterSeconds",
        "inactiveButtonsBrightness",
        "themeId",
    ];
    assert_eq!(writes.len(), 5);
    for w in &writes {
        let Change::PropertyChanged { name, .. } = w else { panic!("unexpected change") };
        assert!(allowed.contains(&name.as_str()), "{name}");
        assert!(!is_sensitive(name));
    }
    assert_eq!(
        writes[2],
        Change::PropertyChanged {
            path: vec![3],
            name: "screenDimAfterSeconds".into(),
            value: Value::Int(60)
        }
    );
    assert_eq!(
        writes[3],
        Change::PropertyChanged {
            path: vec![3],
            name: "inactiveButtonsBrightness".into(),
            value: Value::Int(settings::MIN_SCREEN_BRIGHTNESS)
        }
    );
    assert_eq!(
        writes[4],
        Change::PropertyChanged { path: vec![9], name: "themeId".into(), value: Value::Int(1) }
    );
}

#[test]
fn empty_tree_is_harmless() {
    let tree = Node::new("Rodecaster");
    let all = settings::read(&tree);
    assert_eq!(all, settings::Settings::default());
    assert!(settings::screen_brightness_writes(&tree, 100).is_empty());
    assert!(settings::dim_timer_write(&tree, 60).is_none());
    assert!(settings::revealed_addresses(&tree).is_empty());
}

fn sensitive_values(node: &Node, out: &mut Vec<String>) {
    for (k, v) in &node.props {
        if let Value::String(s) = v
            && is_sensitive(k)
            && s.len() >= 4
        {
            out.push(s.clone());
        }
    }
    for c in &node.children {
        sensitive_values(c, out);
    }
}

#[test]
fn real_console_settings_hide_secrets() {
    let Some(path) = std::env::var_os("OPENSTENTOR_REAL_STATE") else { return };
    let message = std::fs::read(path).expect("read state file");
    let Ok(Change::FullSync(tree)) = decode(&message) else { panic!("not a full sync") };
    let all = settings::read(&tree);
    assert!(all.system.firmware.is_some());
    assert!(all.audio.sample_rate.is_some());
    assert!(all.screen.brightness.is_some());
    let mut secrets = Vec::new();
    sensitive_values(&tree, &mut secrets);
    let text = format!("{all:?}{:?}", settings::revealed_addresses(&tree));
    let leaks = secrets.iter().filter(|s| text.contains(s.as_str())).count();
    assert_eq!(leaks, 0, "sensitive values visible in settings");
}
