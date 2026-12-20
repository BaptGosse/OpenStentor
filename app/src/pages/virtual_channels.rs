//! The tab "Virtual channels" of the Computer page: a mix of this computer shown as a sentence, what
//! goes in, what happens to it and where it comes out. The mixes are those of Broadcast, Mixes.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use openstentor_computer::console::CaptureChannel;
use openstentor_i18n::tr;
use openstentor_protocol::Node;
use slint::{Color, ComponentHandle, Model, SharedString, Timer, TimerMode};

use super::computer::{FaderInfo, layout_of, offer_names};
use super::recordings::set_rows;
use crate::meters::Source;
use crate::prefs::{self, Preferences};
use crate::softmix::chain::{Effect, EffectKind};
use crate::softmix::chips::{chips, lan_uses};
use crate::softmix::desk::initial;
use crate::softmix::listen::Listener;
use crate::softmix::model::{CEILING_DB, FLOOR_DB, MOST_MIXES, Mix};
use crate::softmix::monitor::Monitor;
use crate::softmix::offer::{self, State, WAY, Way};
use crate::softmix::registry::{Fact, Live, Registry, Role};
use crate::softmix::rows::{level_text, meter_value};
use crate::softmix::starts::{self, Start};
use crate::softmix::words;
use crate::window::At;
use crate::{
    AppWindow, ComputerPage, Pages, ToastKind, Ui, VirtualChannels, VirtualEffect, VirtualInput,
    VirtualSetting, VirtualStart,
};

/// `ComputerPage.tab` of this tab.
pub const TAB: i32 = 3;
/// How often the meters move and the state of the offer is read while the tab is shown.
const TICK: Duration = Duration::from_millis(100);
/// Under this an effect is said to take nothing away, in dB.
const WORK_FROM: f32 = 0.5;
/// How long the list of the outputs is believed: it is read from the settings file.
const OUTPUTS_FOR: Duration = Duration::from_secs(1);
/// The key that makes a channel of the microphone chosen on the Channels page.
const CHOSEN: &str = "chosen";

#[derive(Default)]
struct Memory {
    registry: Option<&'static Registry>,
    open: Option<EffectKind>,
    /// The microphone chosen on the Channels page.
    only: Option<Source>,
    monitor: Monitor,
    listener: Option<Listener>,
    error: String,
    names: Vec<(Source, String)>,
    facts: Vec<(Source, Fact)>,
    /// The outputs that send a mix, and when they were read.
    outputs: Option<(Instant, u16, Vec<SharedString>)>,
    timer: Option<Timer>,
}

fn with<R>(at: &impl At, f: impl FnOnce(&mut Memory) -> R) -> R {
    f(&mut at.state::<Memory>().borrow_mut())
}

fn registry_of(at: &impl At) -> &'static Registry {
    with(at, |m| m.registry).unwrap_or_else(|| crate::softmix::shared())
}

fn rgb(colour: u32) -> Color {
    Color::from_rgb_u8((colour >> 16) as u8, (colour >> 8) as u8, colour as u8)
}

fn source_of(channel: CaptureChannel) -> Source {
    match channel {
        CaptureChannel::Main => Source::MainMix,
        CaptureChannel::Fader(n) => Source::Fader(n),
        CaptureChannel::VirtualFader(n) => Source::VirtualFader(n),
        CaptureChannel::ChatSend => Source::ChatSend,
    }
}

/// What the console says of its faders, as the mixes want to know it.
pub fn facts(faders: &[FaderInfo]) -> Vec<(Source, Fact)> {
    faders
        .iter()
        .map(|f| {
            let role = match f {
                _ if f.source.is_empty() => Role::Nothing,
                _ if f.microphone => Role::Microphone,
                _ if f.pads => Role::Pads,
                _ => Role::Other,
            };
            (source_of(f.channel), Fact { label: f.label.clone(), colour: f.colour, role })
        })
        .collect()
}

fn home_of(ui: &AppWindow) -> Option<PathBuf> {
    ui.session().home().map(|home| home.config)
}

/// Gives the mixes the names, the colours and the kinds of the channels, when the mixes are those of
/// the console of this window.
fn tell(ui: &AppWindow) {
    let registry = registry_of(ui);
    if registry.folder() != home_of(ui) {
        return;
    }
    with(ui, |m| {
        if !m.facts.is_empty() {
            registry.set_facts(m.facts.clone());
            registry.set_names(m.names.iter().cloned().collect());
        }
    });
}

/// Remembers what the console says of its channels. Called whenever its state changes.
pub fn apply(ui: &AppWindow, tree: &Node) {
    let names = crate::channel_names::of(ui).get();
    let named = offer_names(tree, &names);
    let mut facts = facts(&layout_of(tree, &names).faders);
    for (source, name) in &named {
        if facts.iter().all(|(known, _)| known != source) {
            let role = if name.is_empty() { Role::Nothing } else { Role::Other };
            facts.push((*source, Fact { role, ..Fact::of(*source) }));
        }
    }
    let changed = with(ui, |m| {
        let changed = m.facts != facts || m.names != named;
        (m.facts, m.names) = (facts, named);
        changed
    });
    if changed {
        tell(ui);
        render(ui);
    }
}

/// The window shows this console now, so the mixes are its own.
pub fn shown(ui: &AppWindow) {
    tell(ui);
    render(ui);
}

fn input_rows(mix: &Mix, live: &Live, registry: &Registry) -> Vec<VirtualInput> {
    mix.strips
        .iter()
        .enumerate()
        .filter_map(|(index, strip)| {
            let fact = registry.fact(strip.source);
            if fact.role == Role::Nothing && !strip.in_mix {
                return None;
            }
            let name = registry.channel_name(strip.source);
            let label = if fact.label.is_empty() { initial(&name) } else { fact.label };
            Some(VirtualInput {
                index: index as i32,
                label: label.into(),
                name: name.into(),
                colour: fact.colour.map(rgb).unwrap_or_default(),
                has_colour: fact.colour.is_some(),
                in_mix: strip.in_mix,
                level: (strip.level_db * 10.0).round() as i32,
                level_text: level_text(strip.level_db).into(),
                around: strip.around,
                meter: meter_value(live.meters.strip(strip.source)),
            })
        })
        .collect()
}

fn effect_rows(mix: &Mix, live: &Live) -> Vec<VirtualEffect> {
    mix.chain
        .effects()
        .iter()
        .map(|e| {
            let taken = if e.on { live.meters.work(e.kind) } else { 0.0 };
            VirtualEffect {
                slug: e.kind.slug().into(),
                name: words::effect(e.kind).into(),
                explanation: words::explanation(e.kind).into(),
                on: e.on,
                work: if taken >= WORK_FROM {
                    tr!("{db} dB", db = format!("-{:.0}", taken.max(1.0))).into()
                } else {
                    SharedString::default()
                },
            }
        })
        .collect()
}

/// The settings of an effect: one to three in Simple mode, all of them in Advanced.
pub fn setting_rows(effect: &Effect, advanced: bool) -> Vec<VirtualSetting> {
    effect
        .kind
        .params()
        .iter()
        .zip(effect.values)
        .filter(|(p, _)| advanced || p.simple)
        .map(|(p, value)| VirtualSetting {
            key: p.key.into(),
            label: words::setting(effect.kind, p.key).into(),
            value,
            minimum: p.min,
            maximum: p.max,
            step: p.step,
            usual: p.default,
            reading: words::reading(p, value).into(),
        })
        .collect()
}

fn start_rows(only: Option<&str>) -> Vec<VirtualStart> {
    let row = |start: Start| VirtualStart {
        slug: start.slug().into(),
        name: start.name().into(),
        explanation: start.explanation().into(),
    };
    match only {
        Some(name) => std::iter::once(VirtualStart {
            slug: CHOSEN.into(),
            name: tr!("{name}, cleaned", name = name).into(),
            explanation: tr!("Only {name}, without the rumble and the background noise.", name = name).into(),
        })
        .chain(Start::ALL.map(row))
        .collect(),
        None => Start::ALL.map(row).to_vec(),
    }
}

/// How the offer goes, for the page: 0 running, 1 waiting, 2 in trouble, with the words for it.
pub fn offer_words(state: Option<&State>) -> (i32, String) {
    match state {
        Some(State::Running) => (0, tr!("Other programs can choose it now.")),
        None => (1, tr!("Getting ready…")),
        Some(State::Waiting) => {
            (1, tr!("Waiting for the sound of the console. It has to be plugged in, in multitrack mode."))
        }
        Some(State::NoTool) => (
            2,
            tr!(
                "{tool} is not installed. It comes with pipewire-utils on Fedora, pipewire-bin on Debian and Ubuntu, and pipewire on Arch.",
                tool = "pw-cat"
            ),
        ),
        Some(State::NoCable) => {
            (2, tr!("Each virtual cable carries one channel, and another channel has it already."))
        }
        Some(State::Failed(why)) => (2, tr!("Other programs cannot have it: {why}", why = why)),
    }
}

/// The outputs of Broadcast that send the mix `id`: the radio and those of the local network.
fn outputs_of(ui: &AppWindow, id: u16) -> Vec<SharedString> {
    let kept = with(ui, |m| m.outputs.clone());
    if let Some((at, of, outputs)) = kept
        && of == id
        && at.elapsed() < OUTPUTS_FOR
    {
        return outputs;
    }
    let prefs = Preferences::load(&prefs::path());
    let mut uses = super::app_settings::radio_uses();
    uses.extend(lan_uses(&prefs.lan, &|_| true));
    let outputs: Vec<SharedString> = chips(&uses, id).into_iter().map(SharedString::from).collect();
    with(ui, |m| m.outputs = Some((Instant::now(), id, outputs.clone())));
    outputs
}

/// Puts the chosen virtual channel on the page.
pub fn render(ui: &AppWindow) {
    let registry = registry_of(ui);
    let page = ui.global::<VirtualChannels>();
    let list = registry.list();
    let names: Vec<SharedString> = list.iter().map(|(_, name)| name.as_str().into()).collect();
    set_rows(page.get_names(), names, |m| page.set_names(m));
    page.set_can_add(list.len() < MOST_MIXES);
    page.set_offer_way(i32::from(WAY == Way::Cable));
    page.set_has_cable(!offer::known_cables().is_empty());
    let (open, only, error, listening) =
        with(ui, |m| (m.open, m.only, m.error.clone(), m.listener.is_some()));
    let only = only.map(|source| registry.channel_name(source));
    page.set_only_name(only.clone().unwrap_or_default().into());
    set_rows(page.get_starts(), start_rows(only.as_deref()), |m| page.set_starts(m));
    page.set_error(error.into());
    page.set_listening(listening);
    let Some(live) = registry.selected().and_then(|id| registry.get(id)) else {
        page.set_current(-1);
        return;
    };
    let mix = live.mix();
    page.set_current(list.iter().position(|(id, _)| *id == mix.id).map_or(-1, |p| p as i32));
    page.set_name(mix.name.as_str().into());
    page.set_sentence(words::sentence(&mix, registry).into());
    page.set_empty(mix.strips.iter().all(|s| !s.in_mix));
    page.set_any_effect(!mix.chain.is_off());
    page.set_delay(mix.chain.delay_ms() as i32);
    page.set_stereo(mix.stereo);
    set_rows(page.get_inputs(), input_rows(&mix, &live, registry), |m| page.set_inputs(m));
    set_rows(page.get_effects(), effect_rows(&mix, &live), |m| page.set_effects(m));
    let advanced = ui.global::<Ui>().get_advanced();
    let settings = open.map(|kind| setting_rows(mix.chain.effect(kind), advanced)).unwrap_or_default();
    set_rows(page.get_settings(), settings, |m| page.set_settings(m));
    page.set_open_effect(open.map(EffectKind::slug).unwrap_or_default().into());
    page.set_meter(meter_value(live.meters.out()));
    set_rows(page.get_outputs(), outputs_of(ui, mix.id), |m| page.set_outputs(m));
    show_offer(ui, &mix);
}

fn show_offer(ui: &AppWindow, mix: &Mix) {
    let page = ui.global::<VirtualChannels>();
    page.set_offer(mix.offer);
    let told = offer::offer_of(mix.id).filter(|_| mix.offer);
    let (state, text) = offer_words(told.as_ref().map(|o| &o.state));
    let name = told.map(|o| o.name).unwrap_or_default();
    page.set_offer_state(state);
    page.set_offer_text(text.into());
    let names = ui.global::<ComputerPage>().get_source_names();
    let index = (!name.is_empty()).then(|| names.iter().position(|n| n == name.as_str())).flatten();
    page.set_source_index(index.map_or(-1, |i| i as i32));
    page.set_offer_name(name.into());
}

fn on_screen(ui: &AppWindow) -> bool {
    ui.get_page() == ui.global::<Pages>().get_computer() && ui.global::<ComputerPage>().get_tab() == TAB
}

/// While the tab is shown: computes the channel so that its meters move, unless something else does, and
/// shows what changed. Nothing is read from the console otherwise.
fn tick(ui: &AppWindow) {
    let here = on_screen(ui);
    let selected = registry_of(ui).selected();
    with(ui, |m| {
        let offered = selected.and_then(offer::offer_of).is_some_and(|o| o.state == State::Running);
        m.monitor.follow(selected.filter(|_| here && !offered && m.listener.is_none()));
        if !here || m.listener.as_ref().is_some_and(|l| Some(l.mix()) != selected) {
            m.listener = None;
        }
    });
    if here {
        render(ui);
    }
}

/// Changes the chosen virtual channel and shows it, with what went wrong if anything did.
fn edit(ui: &AppWindow, change: impl FnOnce(&mut Mix)) {
    let registry = registry_of(ui);
    let Some(id) = registry.selected() else { return };
    let error = registry.edit(id, change).err().unwrap_or_default();
    with(ui, |m| m.error = error);
    render(ui);
}

fn start(ui: &AppWindow, slug: &str) {
    let chosen = slug == CHOSEN;
    let Some(start) = (if chosen { Some(Start::Microphones) } else { Start::from_slug(slug) }) else {
        return;
    };
    let registry = registry_of(ui);
    let only = with(ui, |m| m.only.take()).filter(|_| chosen);
    let name =
        only.map(|source| tr!("{name}, cleaned", name = registry.channel_name(source))).unwrap_or_default();
    let sources = starts::sources(registry);
    let made = starts::create(registry, &sources, start, &name, only.as_ref().map(std::slice::from_ref));
    let done = made.and_then(|id| registry.edit(id, |m| m.offer = WAY == Way::Source));
    match done {
        Ok(()) => {
            with(ui, |m| {
                m.error.clear();
                m.open = None;
            });
            ui.global::<VirtualChannels>().set_starting(false);
        }
        Err(why) => ui.global::<Ui>().invoke_notify(ToastKind::Error, why.into()),
    }
    render(ui);
}

/// Opens the tab for one microphone: on the virtual channel that cleans it already, else on the key that
/// makes one. `index` is the position of the channel on the Channels page.
fn clean(ui: &AppWindow, index: i32) {
    let registry = registry_of(ui);
    let source = usize::try_from(index).ok().and_then(|i| with(ui, |m| m.facts.get(i).map(|(s, _)| *s)));
    let Some(source) = source else { return };
    let page = ui.global::<VirtualChannels>();
    match starts::cleaning(registry, source) {
        Some(id) => {
            registry.select(id);
            with(ui, |m| m.only = None);
            page.set_starting(false);
        }
        None => {
            with(ui, |m| m.only = Some(source));
            page.set_starting(true);
        }
    }
    ui.global::<ComputerPage>().set_tab(TAB);
    ui.set_page(ui.global::<Pages>().get_computer());
    render(ui);
}

fn open(ui: &AppWindow, kind: Option<EffectKind>) {
    with(ui, |m| m.open = kind);
    render(ui);
}

/// Connects the tab to the mixes of the application.
pub fn wire(ui: &AppWindow) {
    wire_to(ui, crate::softmix::shared());
}

/// Like [`wire`], with other mixes than those of the application.
pub fn wire_to(ui: &AppWindow, registry: &'static Registry) {
    offer::keep();
    with(ui, |m| m.registry = Some(registry));
    let page = ui.global::<VirtualChannels>();
    let weak = ui.as_weak();
    page.on_chosen(move |i| {
        let Some(ui) = weak.upgrade() else { return };
        let registry = registry_of(&ui);
        if let Some((id, _)) = usize::try_from(i).ok().and_then(|i| registry.list().get(i).cloned()) {
            registry.select(id);
            with(&ui, |m| m.error.clear());
            render(&ui);
        }
    });
    let weak = ui.as_weak();
    page.on_started(move |slug| {
        if let Some(ui) = weak.upgrade() {
            start(&ui, &slug);
        }
    });
    let weak = ui.as_weak();
    page.on_renamed(move |name| {
        if let Some(ui) = weak.upgrade() {
            edit(&ui, |m| m.name = name.to_string());
        }
    });
    let weak = ui.as_weak();
    page.on_input_switched(move |index, on| {
        let (Some(ui), Ok(index)) = (weak.upgrade(), usize::try_from(index)) else { return };
        edit(&ui, |m| {
            if let Some(strip) = m.strips.get_mut(index) {
                strip.in_mix = on;
                strip.mute = false;
            }
        });
    });
    let weak = ui.as_weak();
    page.on_input_levelled(move |index, tenths| {
        let (Some(ui), Ok(index)) = (weak.upgrade(), usize::try_from(index)) else { return };
        edit(&ui, |m| {
            if let Some(strip) = m.strips.get_mut(index) {
                strip.level_db = (tenths as f32 / 10.0).clamp(FLOOR_DB, CEILING_DB);
            }
        });
    });
    let weak = ui.as_weak();
    page.on_input_sent_around(move |index, around| {
        let (Some(ui), Ok(index)) = (weak.upgrade(), usize::try_from(index)) else { return };
        edit(&ui, |m| {
            if let Some(strip) = m.strips.get_mut(index) {
                strip.around = around;
            }
        });
    });
    let weak = ui.as_weak();
    page.on_effect_switched(move |slug, on| {
        let (Some(ui), Some(kind)) = (weak.upgrade(), EffectKind::from_slug(&slug)) else { return };
        if on {
            with(&ui, |m| m.open = Some(kind));
        }
        edit(&ui, |m| m.chain.effect_mut(kind).on = on);
    });
    let weak = ui.as_weak();
    page.on_effect_opened(move |slug| {
        if let Some(ui) = weak.upgrade() {
            open(&ui, EffectKind::from_slug(&slug));
        }
    });
    let weak = ui.as_weak();
    page.on_effect_moved(move |slug, place| {
        let (Some(ui), Some(kind)) = (weak.upgrade(), EffectKind::from_slug(&slug)) else { return };
        if let Ok(place) = usize::try_from(place) {
            edit(&ui, |m| m.chain.move_to(kind, place));
        }
    });
    let weak = ui.as_weak();
    page.on_effect_set(move |slug, key, value| {
        let (Some(ui), Some(kind)) = (weak.upgrade(), EffectKind::from_slug(&slug)) else { return };
        edit(&ui, |m| {
            m.chain.effect_mut(kind).set(&key, value);
        });
    });
    let weak = ui.as_weak();
    page.on_offered(move |on| {
        if let Some(ui) = weak.upgrade() {
            edit(&ui, |m| m.offer = on);
        }
    });
    let weak = ui.as_weak();
    page.on_stereo_chosen(move |stereo| {
        if let Some(ui) = weak.upgrade() {
            edit(&ui, |m| m.stereo = stereo);
        }
    });
    let weak = ui.as_weak();
    page.on_listen(move |on| {
        let Some(ui) = weak.upgrade() else { return };
        with(&ui, |m| m.listener = None);
        let selected = registry_of(&ui).selected().filter(|_| on);
        match selected.map(Listener::start) {
            Some(Ok(listener)) => with(&ui, |m| m.listener = Some(listener)),
            Some(Err(why)) => ui.global::<Ui>().invoke_notify(ToastKind::Warning, why.into()),
            None => {}
        }
        render(&ui);
    });
    let weak = ui.as_weak();
    page.on_deleted(move || {
        let Some(ui) = weak.upgrade() else { return };
        let registry = registry_of(&ui);
        with(&ui, |m| m.listener = None);
        let removed = registry.selected().map_or(Ok(()), |id| registry.remove(id));
        if let Err(why) = removed {
            ui.global::<Ui>().invoke_notify(ToastKind::Error, why.into());
        }
        render(&ui);
    });
    let weak = ui.as_weak();
    page.on_clean(move |index| {
        if let Some(ui) = weak.upgrade() {
            clean(&ui, index);
        }
    });
    let weak = ui.as_weak();
    page.on_leave_starts(move || {
        if let Some(ui) = weak.upgrade() {
            with(&ui, |m| m.only = None);
            ui.global::<VirtualChannels>().set_starting(false);
            render(&ui);
        }
    });
    let timer = Timer::default();
    let weak = ui.as_weak();
    timer.start(TimerMode::Repeated, TICK, move || {
        if let Some(ui) = weak.upgrade() {
            tick(&ui);
            super::computer::follow_songs(&ui);
        }
    });
    with(ui, |m| m.timer = Some(timer));
    render(ui);
}

/// Makes a virtual channel for the pictures of the demo, once the console said what its channels are;
/// `effect` opens the noise reduction.
pub fn demo(ui: &AppWindow, effect: bool) {
    let weak = ui.as_weak();
    Timer::single_shot(Duration::from_millis(900), move || {
        let mut shown = None;
        crate::desk::with(|desk| shown = desk.main_window());
        let Some(ui) = shown.or_else(|| weak.upgrade()) else { return };
        if registry_of(&ui).list().is_empty() {
            start(&ui, Start::MicrophonesAndPads.slug());
        }
        if effect {
            open(&ui, Some(EffectKind::Noise));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fader(channel: CaptureChannel, source: &str, microphone: bool, pads: bool) -> FaderInfo {
        FaderInfo {
            channel,
            label: "1".into(),
            source: source.into(),
            colour: Some(0xff11_2233),
            microphone,
            pads,
        }
    }

    #[test]
    fn the_faders_tell_which_channels_are_microphones_pads_or_empty() {
        let told = facts(&[
            fader(CaptureChannel::Fader(1), "Input 1", true, false),
            fader(CaptureChannel::Fader(2), "", true, false),
            fader(CaptureChannel::VirtualFader(2), "Sound pads", false, true),
            fader(CaptureChannel::Fader(5), "Music", false, false),
        ]);
        let roles: Vec<(Source, Role)> = told.iter().map(|(s, f)| (*s, f.role)).collect();
        assert_eq!(
            roles,
            [
                (Source::Fader(1), Role::Microphone),
                (Source::Fader(2), Role::Nothing),
                (Source::VirtualFader(2), Role::Pads),
                (Source::Fader(5), Role::Other),
            ]
        );
    }

    #[test]
    fn advanced_mode_shows_every_setting_and_simple_mode_the_plain_ones() {
        for kind in EffectKind::ALL {
            let effect = Effect::new(kind);
            let (simple, all) = (setting_rows(&effect, false), setting_rows(&effect, true));
            assert!((1..=3).contains(&simple.len()) && all.len() == kind.params().len());
            assert!(all.iter().all(|s| !s.label.is_empty() && !s.reading.is_empty()));
        }
    }

    #[test]
    fn every_state_of_an_offer_has_its_words() {
        assert_eq!(offer_words(Some(&State::Running)).0, 0);
        assert_eq!(offer_words(None).0, 1);
        assert_eq!(offer_words(Some(&State::Waiting)).0, 1);
        for state in [State::NoTool, State::NoCable, State::Failed("busy".into())] {
            let (number, text) = offer_words(Some(&state));
            assert!(number == 2 && !text.is_empty());
        }
    }

    #[test]
    fn one_microphone_is_offered_its_own_start() {
        assert_eq!(start_rows(None).len(), 4);
        let one = start_rows(Some("Alice"));
        assert_eq!(one.len(), 5);
        assert_eq!((one[0].slug.as_str(), one[0].name.as_str()), (CHOSEN, "Alice, cleaned"));
    }
}
