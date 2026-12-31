//! The setup guide: what it reads from the console, when it opens by itself, and what it did.
//!
//! The guide writes nothing of its own. Each step borrows the controls of a page (the application
//! settings, the microphones of the Channels page, the headphones of the Mixes page, the arrangement
//! of the faders, the saving of a show), so their questions, their limits and their undo are the ones
//! of those pages. This module only reads the console, to say what is plugged in and what changed
//! since the guide opened.

use std::sync::atomic::{AtomicBool, Ordering};

use openstentor_device::inputs::{self, MicrophoneType};
use openstentor_device::layout::Layout;
use openstentor_device::mixes::{self, HeadphoneType};
use openstentor_device::settings::{self, FirmwareStatus, KNOWN_LATEST_FIRMWARE, System};
use openstentor_protocol::Node;
use slint::ComponentHandle;

use super::channels::{self, channel_label_for};
use crate::cli::Page;
use crate::window::At;
use crate::{AppWindow, ChannelsPage, GuideInput, GuidePage, MixesPage, Selection};

/// Set at start-up when nothing of an earlier run was found; the first console that answers takes it.
static FIRST_START: AtomicBool = AtomicBool::new(false);

/// What the guide remembers of one console.
#[derive(Default)]
struct State {
    /// The console as it was when the guide opened, to tell what changed.
    start: Option<Reading>,
}

fn with<R>(at: &impl At, f: impl FnOnce(&State) -> R) -> R {
    f(&at.state::<State>().borrow())
}

fn with_mut<R>(at: &impl At, f: impl FnOnce(&mut State) -> R) -> R {
    f(&mut at.state::<State>().borrow_mut())
}

/// One microphone input as the guide compares it.
#[derive(Clone, Debug, PartialEq)]
pub struct Mic {
    pub id: i64,
    pub channel: usize,
    pub model: Option<MicrophoneType>,
    /// `None` when the input has no 48 V.
    pub phantom: Option<bool>,
    pub gain: Option<i64>,
}

impl Mic {
    /// The settings of the input, wherever its channel is.
    fn same_settings(&self, other: &Mic) -> bool {
        self.model == other.model && self.phantom == other.phantom && self.gain == other.gain
    }
}

/// What the guide looks at on the console.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reading {
    pub mics: Vec<Mic>,
    /// The type of each headphone output, in the order of the outputs.
    pub headphones: Vec<Option<HeadphoneType>>,
    /// The source on each fader.
    pub sources: Vec<Option<i64>>,
}

/// How many of each thing differ from the start.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Changes {
    pub mics: usize,
    pub headphones: usize,
    pub faders: usize,
}

pub fn read(tree: &Node) -> Reading {
    let count = tree.children_named("CHANNEL").count();
    let mut mics = Vec::new();
    let mut sources = Vec::new();
    for channel in 0..count {
        let source = inputs::channel_source(tree, channel).filter(|id| *id != inputs::NO_SOURCE);
        sources.push(source);
        let input = source.and_then(|id| inputs::input(tree, id)).filter(|input| input.has_preamp());
        if let Some(input) = input {
            mics.push(Mic {
                id: input.id,
                channel,
                model: input.microphone_type,
                phantom: input.phantom_available().then(|| input.phantom_on()),
                gain: input.gain(),
            });
        }
    }
    let outputs = Layout::of(tree).headphones.clamp(1, 4);
    let mut phones: Vec<(usize, Option<HeadphoneType>)> = mixes::headphones(tree)
        .into_iter()
        .filter(|h| h.index < outputs)
        .map(|h| (h.index, h.kind))
        .collect();
    phones.sort_by_key(|(index, _)| *index);
    Reading { mics, headphones: phones.into_iter().map(|(_, kind)| kind).collect(), sources }
}

/// What changed between the console when the guide opened and the console now.
pub fn changes(start: &Reading, now: &Reading) -> Changes {
    let mics = now
        .mics
        .iter()
        .filter(|mic| {
            start.mics.iter().find(|before| before.id == mic.id).is_none_or(|b| !b.same_settings(mic))
        })
        .count();
    let headphones =
        start.headphones.iter().zip(&now.headphones).filter(|(before, after)| before != after).count();
    let faders = start.sources.iter().zip(&now.sources).filter(|(before, after)| before != after).count();
    Changes { mics, headphones, faders }
}

/// 0 when the version is not known, 1 for the firmware the application knows, 2 for an older one
/// or when the console offers an update, 3 for a newer one.
pub fn firmware_state(system: &System) -> i32 {
    if system.update_available {
        return 2;
    }
    match settings::firmware_status(system.firmware.as_deref()) {
        FirmwareStatus::Unknown => 0,
        FirmwareStatus::UpToDate => 1,
        FirmwareStatus::Older => 2,
        FirmwareStatus::Newer => 3,
    }
}

/// Whether nothing of an earlier run exists: no preferences and no console ever met.
pub fn is_first_start(preferences_exist: bool, consoles_exist: bool) -> bool {
    !preferences_exist && !consoles_exist
}

/// Whether the guide opens by itself: at a first start, over the page the application starts on, and
/// not over a question or a panel the person has opened.
pub fn opens_by_itself(first_start: bool, page: i32, busy: bool) -> bool {
    first_start && page == Page::Console.index() && !busy
}

/// Tells the guide that this run is the first one on this computer.
pub fn expect_first_start() {
    FIRST_START.store(true, Ordering::Relaxed);
}

fn busy(ui: &AppWindow) -> bool {
    let channels = ui.global::<ChannelsPage>();
    ui.global::<Selection>().get_panel()
        || channels.get_confirm_phantom()
        || channels.get_confirm_model()
        || channels.get_confirm_step()
        || channels.get_confirm_source()
        || ui.global::<MixesPage>().get_asking()
}

/// The first console that answers on a first start opens the guide, once, if nothing else is going on.
/// Either way the chance is used: the guide never comes back by itself.
fn open_by_itself(ui: &AppWindow) {
    if !FIRST_START.swap(false, Ordering::Relaxed) {
        return;
    }
    if opens_by_itself(true, ui.get_page(), busy(ui)) {
        ui.global::<GuidePage>().invoke_begin();
    }
}

fn input_rows(ui: &AppWindow, tree: &Node, mics: &[Mic]) -> Vec<GuideInput> {
    let layout = Layout::of(tree);
    let names = crate::channel_names::of(ui).get();
    mics.iter()
        .map(|mic| GuideInput {
            channel: i32::try_from(mic.channel).unwrap_or(0),
            label: channel_label_for(mic.channel, layout.physical_faders).into(),
            name: names.shown(tree, &layout, mic.channel).into(),
            model: mic
                .model
                .filter(|m| m.is_offered())
                .map(MicrophoneType::model_shown)
                .unwrap_or_default()
                .into(),
            phantom_available: mic.phantom.is_some(),
            phantom: mic.phantom == Some(true),
        })
        .collect()
}

fn show(ui: &AppWindow, tree: &Node) {
    let page = ui.global::<GuidePage>();
    let now = read(tree);
    let changed = with(ui, |s| s.start.as_ref().map(|start| changes(start, &now))).unwrap_or_default();
    page.set_mics_changed(i32::try_from(changed.mics).unwrap_or(0));
    page.set_phones_changed(i32::try_from(changed.headphones).unwrap_or(0));
    page.set_faders_changed(i32::try_from(changed.faders).unwrap_or(0));
    if let Some(model) = channels::sync(page.get_inputs(), input_rows(ui, tree, &now.mics)) {
        page.set_inputs(model);
    }
    let system = settings::read(tree).system;
    page.set_firmware_state(firmware_state(&system));
    let latest = match (&system.update_version, system.update_available) {
        (Some(version), true) => version.as_str(),
        _ => KNOWN_LATEST_FIRMWARE,
    };
    page.set_firmware_latest(latest.into());
}

/// The console shows a new state: the guide opens by itself when it should, and shows what the
/// console holds while it is on the screen.
pub fn apply(ui: &AppWindow, tree: &Node) {
    open_by_itself(ui);
    if ui.get_page() != Page::Guide.index() {
        return;
    }
    with_mut(ui, |s| {
        if s.start.is_none() {
            s.start = Some(read(tree));
        }
    });
    show(ui, tree);
}

/// The link to the console changed: what was read of it is forgotten.
pub fn forget(ui: &AppWindow) {
    with_mut(ui, |s| s.start = None);
    let page = ui.global::<GuidePage>();
    page.set_inputs(Default::default());
    page.set_mics_changed(0);
    page.set_phones_changed(0);
    page.set_faders_changed(0);
}

/// Reads the console when the guide opens, so that the last step can say what changed.
pub fn wire(ui: &AppWindow) {
    let weak = ui.as_weak();
    ui.global::<GuidePage>().on_begun(move || {
        let Some(ui) = weak.upgrade() else { return };
        let tree = channels::last_tree(&ui);
        with_mut(&ui, |s| s.start = tree.as_ref().map(read));
        if let Some(tree) = tree {
            show(&ui, &tree);
        }
    });
}

/// Brings the guide to a step for a picture, with the demonstration console as it is: `guide=N` for the
/// step N from 1 to 6. `guide-absent` shows the second step as it is when the console is refused.
pub fn demo(ui: &AppWindow, states: &[String]) {
    use crate::ConnectionStep;
    use slint::{ModelRc, VecModel};
    let step = states.iter().find_map(|s| s.strip_prefix("guide=")).and_then(|n| n.parse::<i32>().ok());
    let absent = states.iter().any(|s| s == "guide-absent");
    if step.is_none() && !absent {
        return;
    }
    let page = ui.global::<GuidePage>();
    page.invoke_begin();
    page.set_step(step.map_or(1, |n| n.clamp(1, 6) - 1));
    if absent {
        let remedy = openstentor_device::remedy::no_access();
        let steps: Vec<ConnectionStep> = remedy
            .steps
            .iter()
            .map(|s| ConnectionStep {
                text: s.text.as_str().into(),
                command: s.command.clone().unwrap_or_default().into(),
            })
            .collect();
        page.set_absent(true);
        page.set_absent_title(remedy.title.as_str().into());
        page.set_absent_steps(ModelRc::new(VecModel::from(steps)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mic(id: i64, channel: usize, phantom: Option<bool>, gain: Option<i64>) -> Mic {
        Mic { id, channel, model: Some(MicrophoneType::Dynamic), phantom, gain }
    }

    #[test]
    fn only_a_computer_without_a_trace_of_the_application_is_at_its_first_start() {
        assert!(is_first_start(false, false));
        assert!(!is_first_start(true, false));
        assert!(!is_first_start(false, true));
        assert!(!is_first_start(true, true));
    }

    #[test]
    fn the_guide_opens_by_itself_only_over_the_start_page_and_over_nothing_else() {
        let console = Page::Console.index();
        assert!(opens_by_itself(true, console, false));
        assert!(!opens_by_itself(false, console, false));
        assert!(!opens_by_itself(true, console, true));
        for page in [Page::Channels, Page::Mixes, Page::Settings, Page::Shows, Page::About, Page::Guide] {
            assert!(!opens_by_itself(true, page.index(), false), "{page:?}");
        }
    }

    #[test]
    fn the_guide_is_a_page_the_command_line_can_name() {
        assert_eq!(Page::of(Page::Guide.index()), Some(Page::Guide));
        assert_eq!(Page::Guide.index(), 101);
    }

    #[test]
    fn nothing_changed_when_the_console_is_as_it_was() {
        let reading = Reading {
            mics: vec![mic(1, 0, Some(false), Some(30))],
            headphones: vec![Some(HeadphoneType::Unknown(0)), None],
            sources: vec![Some(1), None, Some(7)],
        };
        assert_eq!(changes(&reading, &reading.clone()), Changes::default());
    }

    #[test]
    fn a_change_of_48_v_gain_or_model_counts_once_for_its_input() {
        let start = Reading {
            mics: vec![mic(1, 0, Some(false), Some(30)), mic(2, 1, None, Some(20))],
            ..Reading::default()
        };
        let mut now = start.clone();
        now.mics[0].phantom = Some(true);
        now.mics[0].gain = Some(36);
        assert_eq!(changes(&start, &now), Changes { mics: 1, ..Changes::default() });
        now.mics[1].model = Some(MicrophoneType::LineIn);
        assert_eq!(changes(&start, &now).mics, 2);
    }

    #[test]
    fn a_microphone_that_moves_to_another_fader_is_not_a_change_of_the_microphone() {
        let start = Reading {
            mics: vec![mic(1, 0, Some(false), Some(30))],
            sources: vec![Some(1), None],
            ..Reading::default()
        };
        let now = Reading {
            mics: vec![mic(1, 1, Some(false), Some(30))],
            sources: vec![None, Some(1)],
            ..Reading::default()
        };
        assert_eq!(changes(&start, &now), Changes { faders: 2, ..Changes::default() });
    }

    #[test]
    fn headphones_and_faders_are_counted_by_their_place() {
        let start = Reading {
            headphones: vec![None, None, None],
            sources: vec![Some(1), Some(2), Some(3)],
            ..Reading::default()
        };
        let now = Reading {
            headphones: vec![Some(HeadphoneType::Unknown(5)), None, Some(HeadphoneType::Unknown(7))],
            sources: vec![Some(1), Some(3), Some(2)],
            ..Reading::default()
        };
        assert_eq!(changes(&start, &now), Changes { mics: 0, headphones: 2, faders: 2 });
    }

    #[test]
    fn the_firmware_is_told_from_the_one_the_application_knows() {
        let system = |firmware: Option<&str>, update: bool| System {
            firmware: firmware.map(str::to_string),
            update_available: update,
            ..System::default()
        };
        assert_eq!(firmware_state(&system(None, false)), 0);
        assert_eq!(firmware_state(&system(Some(KNOWN_LATEST_FIRMWARE), false)), 1);
        assert_eq!(firmware_state(&system(Some("1.0.0"), false)), 2);
        assert_eq!(firmware_state(&system(Some("99.0.0"), false)), 3);
        assert_eq!(firmware_state(&system(Some(KNOWN_LATEST_FIRMWARE), true)), 2);
    }
}
