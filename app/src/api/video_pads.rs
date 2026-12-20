//! The video pads of the console, which OpenStentor gives a meaning in OBS when no RØDECaster Video
//! is there to answer them. A video pad holds a `padRCVSyncPadType`; what it does in OBS is chosen
//! in a [`VideoSetup`]. Everything here is pure, so it can be tested without OBS or a console.

use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};

use openstentor_device::pads::options::{self, SyncAction};
use openstentor_device::pads::{self, PadType};
use openstentor_i18n::tr;
use openstentor_protocol::{Change, Node};
use serde::{Deserialize, Serialize};

use super::obs::{Do, State, Toggle};
use super::obs_show::{COLOUR_AIR, COLOUR_PREVIEW};

/// Cameras, the video inputs of the console.
pub const CAMERAS: usize = 6;
/// Scenes, media and overlays: A to G.
pub const LETTERS: usize = 7;

/// What the person chose for the video pads.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct VideoSetup {
    /// "Video pads drive OBS".
    pub enabled: bool,
    /// Lights the video pads of the scene on air and in preview.
    pub tally: bool,
    /// A camera or a scene key without a choice takes the scene of OBS of the same number.
    pub in_order: bool,
    /// The scene of Camera 1 to 6.
    pub cameras: Vec<String>,
    /// The scene of Scene A to G.
    pub scenes: Vec<String>,
    /// The media source restarted by Media A to G.
    pub media: Vec<String>,
    /// The source shown or hidden in the scene on air by Overlay A to G.
    pub overlays: Vec<String>,
    /// The scene "Fade to black" goes to.
    pub black: String,
    /// The composition a video pad runs instead of what it does in OBS: the `padRCVSyncPadType` of the
    /// pad, then the number of the composition.
    pub compositions: BTreeMap<i32, u32>,
}

fn chosen(list: &[String], at: usize) -> Option<&str> {
    list.get(at).map(String::as_str).filter(|s| !s.is_empty())
}

/// Sets entry `at` of `list`, growing it as needed.
pub fn put(list: &mut Vec<String>, at: usize, value: &str) {
    if list.len() <= at {
        list.resize(at + 1, String::new());
    }
    list[at] = value.to_string();
}

/// What a video pad does in OBS.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    /// A scene goes on air, or in preview in studio mode.
    Scene(String),
    /// A media source restarts, or stops when it plays.
    Media(String),
    /// A source of the scene on air is shown or hidden.
    Overlay(String),
    /// The black scene goes on air with a fade, or the scene before it comes back.
    FadeToBlack(String),
    /// The preview is taken with the transition chosen.
    Auto,
    /// The preview is taken with a cut.
    Cut,
    /// A composition runs instead of the usual meaning.
    Composition(u32),
}

/// What the video pad with `padRCVSyncPadType` `raw` does, given the scenes of OBS in their order.
pub fn step_for(setup: &VideoSetup, obs_scenes: &[String], raw: i32) -> Option<Step> {
    if let Some(id) = setup.compositions.get(&raw) {
        return Some(Step::Composition(*id));
    }
    let scene = |list: &[String], n: u8| {
        let at = usize::from(n.max(1)) - 1;
        let in_order = || chosen(obs_scenes, at).filter(|_| setup.in_order);
        chosen(list, at).or_else(in_order).map(|s| Step::Scene(s.to_string()))
    };
    match SyncAction::from_raw(raw) {
        SyncAction::Input(n) => scene(&setup.cameras, n),
        SyncAction::Scene(n) => scene(&setup.scenes, n),
        SyncAction::Media(n) => {
            chosen(&setup.media, usize::from(n.max(1)) - 1).map(|s| Step::Media(s.into()))
        }
        SyncAction::Overlay(n) => {
            chosen(&setup.overlays, usize::from(n.max(1)) - 1).map(|s| Step::Overlay(s.into()))
        }
        SyncAction::FadeToBlack => {
            Some(setup.black.as_str()).filter(|s| !s.is_empty()).map(|s| Step::FadeToBlack(s.into()))
        }
        SyncAction::AutoTransition => Some(Step::Auto),
        SyncAction::Cut => Some(Step::Cut),
        SyncAction::Other(_) => None,
    }
}

/// Every choice of a video pad, with its `padRCVSyncPadType` and its name: the cameras, then Scene,
/// Media and Overlay A to G, then the controls.
pub fn choices() -> Vec<(i32, String)> {
    const LETTERS_NAMES: [&str; LETTERS] = ["A", "B", "C", "D", "E", "F", "G"];
    let mut all = Vec::new();
    for n in 1..=CAMERAS {
        all.push((SyncAction::Input(n as u8).raw(), tr!("Camera {number}", number = n)));
    }
    for (n, letter) in LETTERS_NAMES.iter().enumerate() {
        all.push((SyncAction::Scene(n as u8 + 1).raw(), tr!("Scene {letter}", letter = letter)));
    }
    for (n, letter) in LETTERS_NAMES.iter().enumerate() {
        all.push((SyncAction::Media(n as u8 + 1).raw(), tr!("Media {letter}", letter = letter)));
    }
    for (n, letter) in LETTERS_NAMES.iter().enumerate() {
        all.push((SyncAction::Overlay(n as u8 + 1).raw(), tr!("Overlay {letter}", letter = letter)));
    }
    all.push((SyncAction::FadeToBlack.raw(), tr!("Fade to black")));
    all.push((SyncAction::AutoTransition.raw(), tr!("Auto")));
    all.push((SyncAction::Cut.raw(), tr!("video action" => "Cut")));
    all
}

/// What the person reads next to a choice of the pad editor: "Interview", or that nothing is chosen.
pub fn meaning(setup: &VideoSetup, obs_scenes: &[String], raw: i32) -> String {
    match step_for(setup, obs_scenes, raw) {
        Some(Step::Scene(name) | Step::Media(name) | Step::Overlay(name) | Step::FadeToBlack(name)) => name,
        Some(Step::Auto) => tr!("Takes the preview"),
        Some(Step::Cut) => tr!("Takes the preview with a cut"),
        Some(Step::Composition(id)) => {
            match crate::compositions::find(&crate::compositions::Reference::Id(id)) {
                Some(c) => tr!("Runs the composition {name}", name = c.name),
                None => tr!("Runs a composition that no longer exists"),
            }
        }
        None => tr!("Nothing chosen in OBS"),
    }
}

/// What starts a press: the answer for OBS, and what is remembered for the next press.
#[derive(Debug, Default)]
pub struct Runner {
    before_black: Option<String>,
}

impl Runner {
    /// The request that goes to OBS for `step`, given what OBS shows now.
    pub fn act(&mut self, step: &Step, state: &State) -> Option<Do> {
        Some(match step {
            Step::Scene(name) => Do::Switch(name.clone()),
            Step::Media(input) => Do::MediaToggle(input.clone()),
            Step::Overlay(source) => Do::Source {
                scene: state.program.clone().filter(|s| !s.is_empty())?,
                source: source.clone(),
                show: Toggle::Flip,
            },
            Step::FadeToBlack(black) => {
                if state.program.as_deref() == Some(black.as_str()) {
                    Do::Fade(self.before_black.take()?)
                } else {
                    self.before_black = state.program.clone();
                    Do::Fade(black.clone())
                }
            }
            Step::Auto => Do::Take,
            Step::Cut => Do::Cut,
            Step::Composition(_) => return None,
        })
    }
}

/// The colours of the video pads that follow OBS: each video pad (index, `padRCVSyncPadType`) whose
/// scene is on air is red, in preview green.
pub fn tally(
    setup: &VideoSetup,
    obs_scenes: &[String],
    state: &State,
    pads: &[(i32, i32)],
) -> BTreeMap<i32, i32> {
    if !setup.enabled || !setup.tally {
        return BTreeMap::new();
    }
    pads.iter()
        .filter_map(|(index, raw)| {
            let Some(Step::Scene(scene)) = step_for(setup, obs_scenes, *raw) else { return None };
            if state.program.as_deref() == Some(scene.as_str()) {
                Some((*index, COLOUR_AIR))
            } else if state.studio && state.preview.as_deref() == Some(scene.as_str()) {
                Some((*index, COLOUR_PREVIEW))
            } else {
                None
            }
        })
        .collect()
}

/// The video layout given to a bank of `slots` pads: cameras, then scenes, then the controls.
pub fn layout(slots: usize) -> Vec<SyncAction> {
    let all = [
        SyncAction::Input(1),
        SyncAction::Input(2),
        SyncAction::Input(3),
        SyncAction::Scene(1),
        SyncAction::Scene(2),
        SyncAction::Overlay(1),
        SyncAction::AutoTransition,
        SyncAction::Cut,
    ];
    if slots >= all.len() {
        return all.to_vec();
    }
    let small = [
        SyncAction::Input(1),
        SyncAction::Input(2),
        SyncAction::Scene(1),
        SyncAction::Scene(2),
        SyncAction::AutoTransition,
        SyncAction::Cut,
    ];
    small.iter().take(slots).copied().collect()
}

/// Whether the person has not named the pad themselves: it has no name, the console's own name for a
/// new video pad, or the name of a scene or source of the setup, which this application wrote.
pub fn renamable(name: &str, setup: &VideoSetup, obs_scenes: &[String]) -> bool {
    let name = name.trim();
    name.is_empty()
        || name.starts_with("RCV")
        || [&setup.cameras, &setup.scenes, &setup.media, &setup.overlays, obs_scenes]
            .iter()
            .any(|list| list.iter().any(|item| item == name))
        || name == setup.black
}

/// The writes that name each video pad after what it does in OBS, leaving a name the person chose.
pub fn name_writes(tree: &Node, setup: &VideoSetup, obs_scenes: &[String]) -> Vec<Change> {
    pads::pads(tree)
        .into_iter()
        .filter(|p| p.kind == PadType::Video)
        .filter_map(|p| {
            let wanted = match step_for(setup, obs_scenes, p.rcv_sync_pad_type)? {
                Step::Scene(n) | Step::Media(n) | Step::Overlay(n) | Step::FadeToBlack(n) => n,
                Step::Auto | Step::Cut | Step::Composition(_) => return None,
            };
            (p.name != wanted && renamable(&p.name, setup, obs_scenes))
                .then(|| pads::rename_write(&p, &wanted))
        })
        .collect()
}

/// The writes that make `bank` a video bank: empty pads become video pads, and video pads get the
/// usual layout. A pad of another type is left alone.
pub fn bank_writes(tree: &Node, bank: usize) -> Vec<Change> {
    let grid = pads::Grid::of(tree);
    let wanted = layout(grid.per_bank());
    let mut out = Vec::new();
    for (slot, action) in wanted.into_iter().enumerate() {
        let Some(index) = grid.pad_index(bank, slot) else { continue };
        match pads::find_pad(tree, index) {
            Some(pad) if pad.kind == PadType::Video => {
                out.extend(options::sync_writes(&pad, action).unwrap_or_default());
            }
            _ => out.extend(crate::pages::pads::create_writes(tree, index, PadType::Video.raw())),
        }
    }
    out
}

static ACTIVE: OnceLock<Mutex<Option<VideoSetup>>> = OnceLock::new();

/// Publishes the setup while the video pads drive OBS, for the pad editor to read.
pub fn publish(setup: Option<VideoSetup>) {
    let cell = ACTIVE.get_or_init(|| Mutex::new(None));
    *cell.lock().unwrap_or_else(|e| e.into_inner()) = setup;
}

/// The setup published, when the video pads drive OBS.
pub fn published() -> Option<VideoSetup> {
    ACTIVE.get()?.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_composition_replaces_what_a_video_pad_does_in_obs() {
        let s = scenes();
        let mut setup = setup();
        let scene_a = SyncAction::Scene(1).raw();
        assert!(matches!(step_for(&setup, &s, scene_a), Some(Step::Scene(_))));
        setup.compositions.insert(scene_a, 7);
        assert_eq!(step_for(&setup, &s, scene_a), Some(Step::Composition(7)));
        assert_eq!(Runner::default().act(&Step::Composition(7), &State::default()), None);
        assert!(tally(&setup, &s, &State::default(), &[(0, scene_a)]).is_empty());
        let other = SyncAction::Scene(2).raw();
        assert!(matches!(step_for(&setup, &s, other), Some(Step::Scene(_))));
    }

    #[test]
    fn every_choice_of_a_video_pad_is_listed_once() {
        let all = choices();
        assert_eq!(all.len(), CAMERAS + 3 * LETTERS + 3);
        let mut raws: Vec<i32> = all.iter().map(|(raw, _)| *raw).collect();
        raws.sort_unstable();
        raws.dedup();
        assert_eq!(raws.len(), all.len());
        for (raw, _) in &all {
            assert!(!matches!(SyncAction::from_raw(*raw), SyncAction::Other(_)), "{raw}");
        }
    }

    fn scenes() -> Vec<String> {
        ["Intro", "Interview", "Wide", "Slides", "Guest", "Outro", "Credits"].map(String::from).to_vec()
    }

    fn setup() -> VideoSetup {
        VideoSetup {
            enabled: true,
            tally: true,
            in_order: true,
            cameras: Vec::new(),
            scenes: vec!["".into(), "Slides".into()],
            media: vec!["Jingle".into()],
            overlays: vec!["Logo".into()],
            black: "Black".into(),
            compositions: BTreeMap::new(),
        }
    }

    fn state(program: &str) -> State {
        State { program: Some(program.into()), ..State::default() }
    }

    #[test]
    fn cameras_take_the_first_six_scenes_when_asked() {
        let s = scenes();
        assert_eq!(step_for(&setup(), &s, 0), Some(Step::Scene("Intro".into())));
        assert_eq!(step_for(&setup(), &s, 5), Some(Step::Scene("Outro".into())));
        assert_eq!(step_for(&setup(), &[], 0), None);
        let chosen = VideoSetup { cameras: vec!["Wide".into()], ..setup() };
        assert_eq!(step_for(&chosen, &s, 0), Some(Step::Scene("Wide".into())), "a choice wins");
        assert_eq!(step_for(&chosen, &s, 1), Some(Step::Scene("Interview".into())));
    }

    #[test]
    fn nothing_is_assigned_until_the_person_chooses() {
        let s = scenes();
        let fresh = VideoSetup { enabled: true, ..VideoSetup::default() };
        for (raw, name) in choices() {
            let step = step_for(&fresh, &s, raw);
            assert!(matches!(step, None | Some(Step::Auto | Step::Cut)), "{name}: {step:?}");
        }
        let one = VideoSetup { cameras: vec![String::new(), "Guest".into()], ..fresh };
        assert_eq!(step_for(&one, &s, 0), None);
        assert_eq!(step_for(&one, &s, 1), Some(Step::Scene("Guest".into())));
    }

    #[test]
    fn scenes_follow_the_choice_then_the_first_scenes() {
        let s = scenes();
        assert_eq!(step_for(&setup(), &s, 13), Some(Step::Scene("Intro".into())));
        assert_eq!(step_for(&setup(), &s, 14), Some(Step::Scene("Slides".into())));
        assert_eq!(step_for(&setup(), &s, 15), Some(Step::Scene("Wide".into())));
        assert_eq!(step_for(&setup(), &s[..2], 19), None);
    }

    #[test]
    fn media_and_overlays_need_a_choice() {
        let s = scenes();
        assert_eq!(step_for(&setup(), &s, 6), Some(Step::Media("Jingle".into())));
        assert_eq!(step_for(&setup(), &s, 7), None);
        assert_eq!(step_for(&setup(), &s, 20), Some(Step::Overlay("Logo".into())));
        assert_eq!(step_for(&setup(), &s, 21), None);
    }

    #[test]
    fn the_controls_map_to_the_transitions() {
        let s = scenes();
        assert_eq!(step_for(&setup(), &s, 27), Some(Step::FadeToBlack("Black".into())));
        assert_eq!(step_for(&setup(), &s, 28), Some(Step::Auto));
        assert_eq!(step_for(&setup(), &s, 29), Some(Step::Cut));
        assert_eq!(step_for(&VideoSetup::default(), &s, 27), None);
        assert_eq!(step_for(&setup(), &s, 99), None);
    }

    #[test]
    fn fade_to_black_goes_back_on_the_second_press() {
        let mut runner = Runner::default();
        let step = Step::FadeToBlack("Black".into());
        assert_eq!(runner.act(&step, &state("Interview")), Some(Do::Fade("Black".into())));
        assert_eq!(runner.act(&step, &state("Black")), Some(Do::Fade("Interview".into())));
        assert_eq!(runner.act(&step, &state("Black")), None, "nothing to go back to");
    }

    #[test]
    fn an_overlay_flips_in_the_scene_on_air() {
        let mut runner = Runner::default();
        let got = runner.act(&Step::Overlay("Logo".into()), &state("Wide"));
        assert_eq!(got, Some(Do::Source { scene: "Wide".into(), source: "Logo".into(), show: Toggle::Flip }));
        assert_eq!(runner.act(&Step::Overlay("Logo".into()), &State::default()), None);
    }

    #[test]
    fn the_other_steps_ask_obs_directly() {
        let mut runner = Runner::default();
        let on = state("Wide");
        assert_eq!(runner.act(&Step::Scene("Intro".into()), &on), Some(Do::Switch("Intro".into())));
        assert_eq!(runner.act(&Step::Media("Jingle".into()), &on), Some(Do::MediaToggle("Jingle".into())));
        assert_eq!(runner.act(&Step::Auto, &on), Some(Do::Take));
        assert_eq!(runner.act(&Step::Cut, &on), Some(Do::Cut));
    }

    #[test]
    fn video_pads_are_lit_like_the_scenes() {
        let s = scenes();
        let mut on = state("Interview");
        on.studio = true;
        on.preview = Some("Wide".into());
        let pads = [(56, 0), (57, 1), (58, 2), (59, 20), (60, 28)];
        let got = tally(&setup(), &s, &on, &pads);
        assert_eq!(got, BTreeMap::from([(57, COLOUR_AIR), (58, COLOUR_PREVIEW)]));
        let mut off = setup();
        off.tally = false;
        assert!(tally(&off, &s, &on, &pads).is_empty());
    }

    #[test]
    fn only_default_names_are_replaced() {
        let s = scenes();
        assert!(renamable("", &setup(), &s));
        assert!(renamable("RCV Input 1", &setup(), &s));
        assert!(renamable("Interview", &setup(), &s));
        assert!(!renamable("My own", &setup(), &s));
    }

    #[test]
    fn the_layout_fits_the_bank() {
        assert_eq!(layout(8).len(), 8);
        assert_eq!(layout(6).len(), 6);
        assert_eq!(layout(3), [SyncAction::Input(1), SyncAction::Input(2), SyncAction::Scene(1)]);
    }

    #[test]
    fn the_setup_round_trips_and_old_files_load() {
        let json = serde_json::to_string(&setup()).expect("json");
        assert_eq!(serde_json::from_str::<VideoSetup>(&json).expect("back"), setup());
        assert_eq!(serde_json::from_str::<VideoSetup>("{}").expect("old"), VideoSetup::default());
    }

    #[test]
    fn the_meaning_says_what_is_chosen() {
        let s = scenes();
        assert_eq!(meaning(&setup(), &s, 14), "Slides");
        assert_eq!(meaning(&setup(), &s, 7), tr!("Nothing chosen in OBS"));
    }
}
