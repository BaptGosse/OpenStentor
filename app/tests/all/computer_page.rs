use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use openstentor_app::computer::{ComputerWorker, Mode, Scenario, Update};
use openstentor_app::pages::computer as page;
use openstentor_app::{AppWindow, ComputerPage};
use openstentor_device::SimulatedConsole;
use slint::{ComponentHandle, Model};

struct Harness {
    ui: AppWindow,
    worker: Option<ComputerWorker>,
    updates: Receiver<Update>,
    dir: tempfile::TempDir,
    notices: Vec<String>,
}

fn start(scenario: Scenario) -> Harness {
    i_slint_backend_testing::init_no_event_loop();
    let ui = AppWindow::new().expect("window");
    ui.window().set_size(slint::LogicalSize::new(1280.0, 800.0));
    ui.set_page(8);
    let dir = tempfile::tempdir().expect("dir");
    let (tx, updates) = mpsc::channel();
    let worker = ComputerWorker::spawn(
        Mode::Demo { dir: dir.path().to_path_buf(), scenario, duo: false },
        move |update| {
            let _ = tx.send(update);
        },
    );
    page::wire(&ui, worker.sender());
    Harness { ui, worker: Some(worker), updates, dir, notices: Vec::new() }
}

impl Harness {
    fn page(&self) -> ComputerPage<'_> {
        self.ui.global::<ComputerPage>()
    }

    fn pump_until(&mut self, what: &str, done: impl Fn(&AppWindow) -> bool) {
        let deadline = Instant::now() + Duration::from_secs(12);
        while Instant::now() < deadline {
            if done(&self.ui) {
                return;
            }
            if let Ok(update) = self.updates.recv_timeout(Duration::from_millis(50)) {
                if let Update::Notice { text, .. } = &update {
                    self.notices.push(text.clone());
                }
                page::handle(&self.ui, update);
            }
        }
        panic!("timed out waiting for: {what}; notices: {:?}", self.notices);
    }

    fn app(&self, name: &str) -> Option<openstentor_app::AppItem> {
        self.page().get_apps().iter().find(|a| a.name == name)
    }

    fn key_of(&self, name: &str) -> slint::SharedString {
        self.app(name).expect(name).key
    }
}

impl Drop for Harness {
    fn drop(&mut self) {
        if let Some(worker) = self.worker.take() {
            worker.stop();
        }
    }
}

fn ready(ui: &AppWindow) -> bool {
    ui.global::<ComputerPage>().get_apps().row_count() >= 7
}

#[test]
fn a_system_that_chooses_by_itself_says_so_whatever_happens_next() {
    use openstentor_computer::system::Routing;
    static ROUTING: Routing = Routing {
        by_openstentor: false,
        title: "The system chooses",
        explanation: "No program can.",
        steps: &["Open the settings.", "Choose the console."],
        settings: Some("settings:sound"),
    };
    i_slint_backend_testing::init_no_event_loop();
    let ui = AppWindow::new().expect("window");
    page::show_elsewhere(&ui, &ROUTING);
    page::render(&ui);
    let shown = ui.global::<ComputerPage>();
    assert_eq!((shown.get_phase(), shown.get_elsewhere_title().as_str()), (4, ROUTING.title));
    assert_eq!(shown.get_elsewhere_steps().row_count(), 2);
    assert!(shown.get_elsewhere_settings());
}

#[test]
fn applications_appear_in_the_bands_of_the_channels_they_play_on() {
    let mut h = start(Scenario::Normal);
    h.pump_until("the applications", ready);
    assert_eq!(h.page().get_phase(), 1);
    assert_eq!(h.page().get_lanes().row_count(), 7);
    assert_eq!(h.app("Discord").expect("discord").lane, 2);
    assert_eq!(h.app("Podcast Player").expect("podcast").lane, 0);
    assert!(!h.app("Pinned Recorder").expect("pinned").own_device.is_empty());
    h.pump_until("the remembered rule moves Spotify to Music", |ui| {
        ui.global::<ComputerPage>().get_apps().iter().any(|a| a.name == "spotify" && a.lane == 4)
    });
}

#[test]
fn an_application_that_tells_its_song_shows_it() {
    let mut h = start(Scenario::Normal);
    h.pump_until("the applications", ready);
    page::follow_songs(&h.ui);
    assert_eq!(h.app("spotify").expect("spotify").song, "The Paper Boats - Harbour Lights");
    assert_eq!(h.app("Discord").expect("discord").song, "", "it tells nothing");
}

#[test]
fn one_sound_of_an_application_moves_alone() {
    fn lines(ui: &AppWindow) -> Vec<openstentor_app::AppItem> {
        let apps = ui.global::<ComputerPage>().get_apps();
        apps.iter().filter(|a| a.name.starts_with("Zen")).collect()
    }
    let mut h = start(Scenario::Normal);
    h.pump_until("the applications", ready);
    let whole = lines(&h.ui);
    assert!(whole.len() == 1 && whole[0].several && !whole[0].apart && !whole[0].split);
    h.page().invoke_set_apart(whole[0].key.clone(), true);
    h.pump_until("a line for each sound", |ui| lines(ui).len() == 2);
    let before = lines(&h.ui);
    assert!(before.iter().all(|line| line.apart) && before[0].name != before[1].name);
    let to = if before[0].lane == 4 { 3 } else { 4 };
    h.page().invoke_move_app(before[0].key.clone(), to);
    h.page().invoke_set_apart(before[0].key.clone(), false);
    h.pump_until("one line again, its sounds on two channels", |ui| {
        let now = lines(ui);
        now.len() == 1 && now[0].split
    });
    let name = lines(&h.ui)[0].name.clone();
    let told = i_slint_backend_testing::ElementHandle::find_by_accessible_label(&*h.ui, &name)
        .filter_map(|e| e.accessible_description())
        .any(|text| text == "Playing, On several channels");
    assert!(told, "the line does not pretend that one channel has it all");
}

#[test]
fn what_plays_comes_first_in_every_band() {
    let mut h = start(Scenario::Normal);
    h.pump_until("the applications", ready);
    let apps: Vec<_> = h.page().get_apps().iter().collect();
    for lane in 0..h.page().get_lanes().row_count() as i32 {
        let flags: Vec<bool> = apps.iter().filter(|a| a.lane == lane).map(|a| a.active).collect();
        assert!(
            flags.windows(2).all(|w| w[0] || !w[1]),
            "lane {lane}: a silent application stands before one that plays"
        );
    }
}

#[test]
fn bands_count_their_applications_and_fold_only_the_silent_ones() {
    let mut h = start(Scenario::Normal);
    h.pump_until("the applications", ready);
    let apps: Vec<_> = h.page().get_apps().iter().collect();
    for (i, lane) in h.page().get_lanes().iter().enumerate() {
        let here: Vec<_> = apps.iter().filter(|a| a.lane == i as i32).collect();
        assert_eq!(lane.count as usize, here.len(), "lane {i}");
        assert!(here.iter().all(|a| !a.hidden || !a.active), "what plays is never folded");
        let hidden = here.iter().filter(|a| a.hidden).count() as i32;
        assert!(hidden == 0 || (hidden == lane.silent_count && !lane.unfolded), "lane {i}");
        assert!(lane.band || lane.count == 0, "a lane with applications is a band");
    }
}

#[test]
fn the_silent_line_opens_and_closes_a_band() {
    let mut h = start(Scenario::Normal);
    h.pump_until("the applications", ready);
    let foldable = h.page().get_lanes().iter().position(|l| l.silent_count > 0);
    let Some(lane) = foldable else { return };
    assert!(h.page().get_apps().iter().any(|a| a.lane == lane as i32 && a.hidden));
    h.page().invoke_toggle_silent(lane as i32);
    assert!(h.page().get_apps().iter().all(|a| !a.hidden || a.lane != lane as i32));
    assert!(h.page().get_lanes().row_data(lane).expect("lane").unfolded);
    h.page().invoke_toggle_silent(lane as i32);
    assert!(h.page().get_apps().iter().any(|a| a.lane == lane as i32 && a.hidden));
}

#[test]
fn a_search_narrows_the_bands_only_when_there_are_many_applications() {
    let mut h = start(Scenario::Normal);
    h.pump_until("the applications", ready);
    let all = h.page().get_apps().row_count();
    h.page().invoke_filter_changed("zzzz-no-such-application".into());
    if h.page().get_searchable() {
        assert_eq!(h.page().get_apps().row_count(), 0);
        assert!(h.page().get_lanes().iter().all(|l| l.count == 0), "every band is empty");
        h.page().invoke_filter_changed("".into());
    } else {
        assert!(h.page().get_filter().is_empty(), "a search nobody can see is dropped");
    }
    assert_eq!(h.page().get_apps().row_count(), all);
}

#[test]
fn lanes_without_a_fader_or_an_application_are_named_in_one_line() {
    let mut h = start(Scenario::Normal);
    h.pump_until("the applications", ready);
    let lanes = h.page().get_lanes();
    let silent: Vec<_> = lanes.iter().filter(|l| !l.band).map(|l| l.name.to_string()).collect();
    assert_eq!(h.page().get_faderless().is_empty(), silent.is_empty());
    for name in silent {
        assert!(h.page().get_faderless().contains(&name), "{name}");
    }
}

#[test]
fn nothing_is_moved_until_a_rule_exists_or_the_user_asks() {
    let mut h = start(Scenario::Normal);
    h.pump_until("the applications", ready);
    assert_eq!(h.app("Game").expect("game").lane, 1);
    assert_eq!(h.app("Zen").expect("zen").lane, 1);
}

#[test]
fn moving_an_application_puts_it_on_the_chosen_channel() {
    let mut h = start(Scenario::Normal);
    h.pump_until("the applications", ready);
    let key = h.key_of("Game");
    h.page().invoke_move_app(key.clone(), 3);
    assert_eq!(h.app("Game").expect("game").lane, 3, "the card follows at once");
    h.pump_until("the console to follow", |ui| {
        ui.global::<ComputerPage>().get_apps().iter().any(|a| a.name == "Game" && a.lane == 3)
    });
}

#[test]
fn always_here_remembers_and_forgets() {
    let mut h = start(Scenario::Normal);
    h.pump_until("the applications", ready);
    let key = h.key_of("Zen");
    h.page().invoke_remember(key, 3);
    h.pump_until("the rule", |ui| {
        ui.global::<ComputerPage>()
            .get_apps()
            .iter()
            .any(|a| a.name == "Zen" && a.remembered == 3 && !a.rule_id.is_empty())
    });
    let id = h.app("Zen").expect("zen").rule_id;
    h.page().invoke_forget_rule(id);
    h.pump_until("the rule is gone", |ui| {
        ui.global::<ComputerPage>().get_apps().iter().any(|a| a.name == "Zen" && a.remembered == -1)
    });
    assert!(h.dir.path().join("computer-audio.json").exists());
}

#[test]
fn volume_and_mute_answer_at_once() {
    let mut h = start(Scenario::Normal);
    h.pump_until("the applications", ready);
    let key = h.key_of("Game");
    h.page().invoke_set_volume(key.clone(), 0.5);
    h.page().invoke_set_mute(key, true);
    let game = h.app("Game").expect("game");
    assert!((game.volume - 0.5).abs() < 1e-6 && game.muted);
    h.pump_until("the computer to agree", |ui| {
        ui.global::<ComputerPage>().get_apps().iter().any(|a| a.name == "Game" && a.muted)
    });
}

#[test]
fn a_console_in_basic_mode_is_explained_and_its_columns_are_unavailable() {
    let mut h = start(Scenario::Basic);
    h.pump_until("the diagnosis", |ui| ui.global::<ComputerPage>().get_worst() >= 2);
    let page = h.page();
    assert!(page.get_banner().contains("basic"), "{}", page.get_banner());
    assert!(page.get_findings().row_data(0).expect("finding").fix.contains("Multitrack"));
    let lanes = page.get_lanes();
    assert!(!lanes.row_data(3).expect("game").available);
    assert!(!page.get_routing());
}

#[test]
fn a_wrong_card_profile_is_fixed_after_confirmation_only() {
    let mut h = start(Scenario::Profile);
    h.pump_until("the diagnosis", |ui| {
        ui.global::<ComputerPage>().get_findings().iter().any(|f| f.action == "profile")
    });
    assert!(!h.page().get_confirm_profile());
    h.page().invoke_switch_profile();
    h.pump_until("the channels to come back", |ui| {
        let page = ui.global::<ComputerPage>();
        page.get_worst() == 0 && page.get_routing()
    });
}

#[test]
fn missing_tools_are_named_with_their_package() {
    let mut h = start(Scenario::Tools);
    h.pump_until("the diagnosis", |ui| ui.global::<ComputerPage>().get_phase() == 2);
    let fix = h.page().get_findings().row_data(0).expect("finding").fix;
    assert!(fix.contains("pipewire"), "{fix}");
    let banner = h.page().get_banner();
    assert!(banner.contains("PipeWire") && !banner.contains('`'), "{banner}");
}

#[test]
fn a_preset_is_previewed_before_it_changes_anything() {
    let mut h = start(Scenario::Normal);
    h.pump_until("the applications", ready);
    h.page().invoke_preview_preset("four-way".into());
    h.pump_until("the preview", |ui| ui.global::<ComputerPage>().get_preview_open());
    assert!(h.page().get_preview_rows().row_count() > 0);
    assert_eq!(h.app("Game").expect("game").remembered, -1);
    h.page().invoke_apply_preset("four-way".into());
    h.pump_until("the rules", |ui| {
        ui.global::<ComputerPage>().get_apps().iter().any(|a| a.name == "Game" && a.remembered == 3)
    });
}

#[test]
fn a_combined_source_is_checked_then_written_only_when_confirmed() {
    let mut h = start(Scenario::Normal);
    let tree = SimulatedConsole::realistic().tree.expect("tree");
    page::apply(&h.ui, &tree);
    h.pump_until("the applications", ready);
    h.page().invoke_open_form();
    assert!(h.page().get_form_open());
    assert!(h.page().get_noise_available());
    assert!(h.page().get_pads_available());
    h.pump_until("the checks", |ui| !ui.global::<ComputerPage>().get_checking());
    assert!(!h.page().get_check_equivalent().is_empty(), "the hand-made source is recommended");
    let folder = h.dir.path().join("pipewire.conf.d");
    assert!(
        !folder.exists() || std::fs::read_dir(&folder).expect("dir").next().is_none(),
        "checking writes nothing"
    );

    h.page().invoke_install(false);
    std::thread::sleep(Duration::from_millis(300));
    while let Ok(update) = h.updates.try_recv() {
        page::handle(&h.ui, update);
    }
    assert_eq!(h.page().get_form_stage(), 0, "an equivalent source blocks a plain install");

    h.page().invoke_install(true);
    h.pump_until("the file", |ui| ui.global::<ComputerPage>().get_form_stage() == 1);
    assert!(h.page().get_restart_command().contains("systemctl --user restart pipewire"));
    let file = folder.join("60-openstentor-clean-mics-pads.conf");
    assert!(file.is_file());
    h.pump_until("the source listed", |ui| {
        ui.global::<ComputerPage>().get_combined().iter().any(|c| c.slug == "clean-mics-pads")
    });
    h.page().invoke_uninstall("clean-mics-pads".into());
    h.pump_until("the file removed", |ui| {
        !ui.global::<ComputerPage>().get_combined().iter().any(|c| c.slug == "clean-mics-pads")
    });
    assert!(!file.exists());
}

#[test]
fn the_page_opens_on_its_own_without_a_console_window() {
    let h = start(Scenario::Normal);
    assert_eq!(h.page().get_phase(), 0);
}
