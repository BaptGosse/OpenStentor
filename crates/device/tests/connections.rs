//! What the demonstration console says about its transmitters, network, phone and calls, read
//! through the same functions as a real one.

use openstentor_device::settings::{self, CallState, NetworkHelp};
use openstentor_device::wireless::{self, Presence};
use openstentor_device::{DemoScene, SimulatedConsole, is_sensitive};
use openstentor_protocol::{Change, Node};

fn pro(scene: DemoScene) -> Node {
    SimulatedConsole::realistic().with_demo_connections(scene).tree.expect("tree")
}

fn duo(scene: DemoScene) -> Node {
    SimulatedConsole::duo().with_demo_connections(scene).tree.expect("tree")
}

fn everything_read(tree: &Node) -> String {
    format!(
        "{:?}{:?}{:?}{:?}{:?}{:?}",
        wireless::transmitters(tree),
        wireless::revealed_serials(tree),
        settings::read(tree),
        settings::behaviour(tree),
        settings::calls(tree),
        settings::revealed_account(tree),
    )
}

#[test]
fn the_connected_scene_shows_every_good_and_every_attention_state() {
    let tree = pro(DemoScene::Connected);
    let found = wireless::transmitters(&tree);
    assert_eq!(found.len(), 2);
    assert_eq!(found[0].presence(), Presence::Connected);
    assert_eq!((found[0].battery_percent(), found[0].recording), (Some(80), Some(true)));
    assert!(!found[0].battery_low() && !found[0].muted_now(wireless::mute_for(&tree, &found[0])));
    assert!(found[1].battery_low() && found[1].muted_now(None));

    let network = settings::network(&tree);
    assert!(network.wired_connected && network.wifi_connected && network.help().is_none());
    assert!(settings::bluetooth(&tree).connected);

    let states: Vec<CallState> = settings::calls(&tree).slots.iter().map(|s| s.state).collect();
    assert_eq!(states, [CallState::Active, CallState::Connecting, CallState::Expiring]);
}

#[test]
fn the_offline_scene_shows_the_states_that_need_an_explanation() {
    let tree = pro(DemoScene::Offline);
    let found = wireless::transmitters(&tree);
    assert_eq!(found[0].presence(), Presence::Away);
    assert_eq!(found[1].presence(), Presence::Empty);
    assert!(found.iter().all(|t| !t.presence().advice().is_empty()));
    assert_eq!(settings::network(&tree).help(), Some(NetworkHelp::NothingConfigured));
    let phone = settings::bluetooth(&tree);
    assert!(!phone.connected && phone.paired == 1 && phone.help().is_some());
    assert!(settings::calls(&tree).slots.iter().all(|s| s.state == CallState::Idle));
}

#[test]
fn a_refused_wifi_password_is_named_and_a_duo_has_one_receiver() {
    assert_eq!(settings::network(&pro(DemoScene::WifiRefused)).help(), Some(NetworkHelp::WifiPassword));
    assert_eq!(wireless::transmitters(&duo(DemoScene::Connected)).len(), 1);
    assert_eq!(wireless::transmitters(&pro(DemoScene::Connected)).len(), 2);
}

#[test]
fn what_is_read_never_carries_a_serial_a_phone_address_or_a_network_name() {
    for scene in [DemoScene::Connected, DemoScene::Offline, DemoScene::WifiRefused] {
        let tree = pro(scene);
        let text = everything_read(&tree);
        for secret in ["DEMO-TX-0001", "DEMO-TX-0002", "00:00:5E:00:53:01", "home-network", "demo-user"] {
            assert!(!text.contains(secret), "{secret} leaked in {scene:?}");
        }
    }
    let tree = pro(DemoScene::Connected);
    let serials = wireless::revealed_serials(&tree);
    assert_eq!(serials[0].as_ref().map(|s| s.as_str()), Some("DEMO-TX-0001"));
}

#[test]
fn the_clock_writes_touch_two_plain_switches_and_nothing_sensitive() {
    let tree = pro(DemoScene::Connected);
    let writes = [settings::clock_24h_write(&tree, true), settings::clock_on_home_write(&tree, false)];
    for write in writes {
        let Some(Change::PropertyChanged { name, .. }) = write else { panic!("no write") };
        assert!(["systemDateTime24h", "systemDateTimeOnHome"].contains(&name.as_str()));
        assert!(!is_sensitive(&name));
    }
}
