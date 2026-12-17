//! The Shows page: the library of saved shows, the comparison of two setups, the restore of a
//! show and its undo. What it says about a restore comes from the engine only.

pub mod demo;
mod marks;

use openstentor_i18n::{self as i18n, tr, trn};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use openstentor_device::restore::execute::{Controls, Pace, Progress};
use openstentor_device::restore::{
    self, Category, Danger, ItemRef, NotRestorable, Options, Selection, Stage, Step, console, labels,
};
use openstentor_protocol::Node;
use slint::{Color, ComponentHandle, ModelRc, SharedString, VecModel};

use crate::backups::{self, Kind, Vault};
use crate::bridge::PAD_PALETTE;
use crate::dialogs::{Picker, Request};
use crate::shows::{self, Comparison, RestoreJob, RestoreOutcome, ShowInfo, Trash};
use crate::window::{At, WeakWindow};
use crate::worker::{Command, Purpose, SaveShow};
use crate::{
    AppWindow, RestoreCategory, RestoreHand, RestoreItem, RestoreRisk, RestoreSkipped, RestoreStage,
    RestoreStageState, RestoreTouch, ShowEntry, ShowKind, ShowPicturePad, ShowPictureStrip, ShowRestore,
    ShowsPage, ToastKind, Ui, UnderTest, view,
};

const SLOW: Pace = Pace { write_gap: Duration::from_millis(60), ..Pace::CAREFUL };

/// Action of the message that announces the end of a restore.
/// The button of the message that offers to take a restore back.
fn undo_action() -> String {
    tr!("Undo…")
}

/// A change is listed under one of these: a channel, a pad, an output…
type Subject = (Category, ItemRef);

/// What the page works with.
pub struct Setup {
    pub shows_dir: PathBuf,
    /// Local copies of the pad sounds.
    pub sounds_dir: PathBuf,
    pub trash: Rc<dyn Trash>,
    pub picker: Option<Picker>,
    /// Looks for files and stores sounds outside the interface thread.
    pub background: bool,
}

#[derive(Default)]
struct State {
    library: Vec<ShowInfo>,
    backups: Vec<ShowInfo>,
    /// The backup the last restore would be undone from.
    needed: Option<PathBuf>,
    /// The show that restore brought.
    restored: String,
    selected: Option<PathBuf>,
    just_saved: Option<PathBuf>,
    query: String,
    console_show: String,
    /// The user typed the name of the next show.
    named: bool,
    tree: Option<Arc<Node>>,
    /// First side of the comparison being prepared.
    comparing: Option<PathBuf>,
    comparison: Option<Box<Comparison>>,
    chosen: BTreeSet<Subject>,
    allowed: BTreeSet<Danger>,
    stages: Vec<(Stage, RestoreStageState, usize)>,
    controls: Controls,
}

fn with<R>(at: &impl At, f: impl FnOnce(&State) -> R) -> R {
    f(&at.state::<State>().borrow())
}

fn with_mut<R>(at: &impl At, f: impl FnOnce(&mut State) -> R) -> R {
    f(&mut at.state::<State>().borrow_mut())
}

/// The backups of the console of this window.
fn vault(ui: &AppWindow, shows_dir: &Path) -> Vault {
    ui.session().home().map_or_else(|| Vault::below(shows_dir), |home| home.vault)
}

fn model<T: Clone + 'static>(rows: Vec<T>) -> ModelRc<T> {
    ModelRc::from(Rc::new(VecModel::from(rows)))
}

fn strings(lines: impl IntoIterator<Item = String>) -> ModelRc<SharedString> {
    model(lines.into_iter().map(SharedString::from).collect())
}

/// "a, b and c".
fn joined(parts: &[String]) -> String {
    i18n::list(parts)
}

fn say(ui: &AppWindow, kind: ToastKind, text: impl Into<SharedString>) {
    ui.global::<Ui>().invoke_notify(kind, text.into());
}

fn rgb(colour: u32) -> Color {
    Color::from_rgb_u8((colour >> 16) as u8, (colour >> 8) as u8, colour as u8)
}

// ---- The library

fn size_text(bytes: u64) -> String {
    match bytes {
        0..1_000_000 => tr!("{size} kB", size = bytes.div_ceil(1000)),
        _ => tr!("{size} MB", size = i18n::decimal(bytes as f64 / 1e6, 1)),
    }
}

fn contents(show: &ShowInfo) -> String {
    let Some(summary) = show.summary else { return tr!("Every setting of the console").into() };
    let mut parts = vec![
        trn!("{n} channel", "{n} channels", summary.channels),
        trn!("{n} pad", "{n} pads", summary.pads),
    ];
    if show.sounds > 0 {
        parts.push(trn!("{n} sound", "{n} sounds", show.sounds));
    }
    parts.join(", ")
}

fn kind_of(show: &ShowInfo) -> ShowKind {
    let tagged = |kind: Kind| show.tags.iter().any(|t| t == kind.tag());
    match (tagged(Kind::Safety), tagged(Kind::Auto)) {
        (true, _) => ShowKind::SafetyBackup,
        (_, true) => ShowKind::ConnectionBackup,
        _ => ShowKind::Show,
    }
}

/// The name a show is listed under: backups say what they were made for.
fn title(show: &ShowInfo) -> String {
    match kind_of(show) {
        ShowKind::Show => show.name.clone(),
        ShowKind::ConnectionBackup => tr!("{name}, when connected", name = show.name),
        ShowKind::SafetyBackup => {
            let restored = show.notes.split('"').nth(1);
            restored.map_or_else(
                || tr!("Before a restore").into(),
                |name| tr!("Before restoring {name}", name = name),
            )
        }
    }
}

fn entry(show: &ShowInfo, needed: Option<&PathBuf>) -> ShowEntry {
    let kind = kind_of(show);
    let pad_colour =
        |i: Option<u8>| i.and_then(|i| PAD_PALETTE.get(usize::from(i))).copied().unwrap_or(0x4a4a4a);
    ShowEntry {
        path: show.path.to_string_lossy().as_ref().into(),
        name: title(show).into(),
        kind,
        date: show.date().into(),
        contents: contents(show).into(),
        firmware: show.firmware.clone().unwrap_or_default().into(),
        device: show.device.as_str().into(),
        size: format!("{}, {}", if show.archive { ".osshow" } else { ".json" }, size_text(show.bytes)).into(),
        notes: show.notes.as_str().into(),
        tags: if kind == ShowKind::Show { show.tags.join(", ").into() } else { SharedString::new() },
        sounds: show.sounds as i32,
        sound_pads: show.summary.map_or(0, |s| s.sound_pads) as i32,
        redacted: show.redacted,
        needed: needed == Some(&show.path),
        strips: model(
            show.picture
                .strips
                .iter()
                .map(|s| ShowPictureStrip {
                    label: s.label.as_str().into(),
                    name: s.name.as_str().into(),
                    colour: rgb(s.colour.unwrap_or(0)),
                    has_colour: s.colour.is_some(),
                    used: !s.name.is_empty(),
                    level: s.level.map_or(0.0, |l| f32::from(l) / 1000.0),
                    has_level: s.level.is_some(),
                    is_virtual: s.is_virtual,
                })
                .collect(),
        ),
        pads: model(
            show.picture
                .pads
                .iter()
                .map(|p| ShowPicturePad {
                    name: p.name.as_str().into(),
                    colour: rgb(pad_colour(p.colour)),
                    assigned: p.assigned,
                })
                .collect(),
        ),
    }
}

fn matches(show: &ShowInfo, query: &str) -> bool {
    let text = format!("{} {} {}", show.name, show.notes, show.tags.join(" ")).to_lowercase();
    query.to_lowercase().split_whitespace().all(|word| text.contains(word))
}

impl State {
    fn find(&self, path: &Path) -> Option<&ShowInfo> {
        self.library.iter().chain(&self.backups).find(|s| s.path == path)
    }

    fn current(&self) -> Option<&ShowInfo> {
        self.find(self.selected.as_ref()?)
    }

    fn show_selected(&self, ui: &AppWindow) {
        let page = ui.global::<ShowsPage>();
        page.set_has_selected(self.current().is_some());
        page.set_just_saved(self.selected.is_some() && self.selected == self.just_saved);
        if let Some(show) = self.current() {
            page.set_selected(entry(show, self.needed.as_ref()));
        }
    }

    fn show_library(&self, ui: &AppWindow) {
        let page = ui.global::<ShowsPage>();
        let needed = self.needed.as_ref();
        let found = self.library.iter().filter(|s| matches(s, &self.query)).map(|s| entry(s, needed));
        page.set_shows(model(found.collect()));
        page.set_total(self.library.len() as i32);
        page.set_backups(model(self.backups.iter().map(|s| entry(s, needed)).collect()));
        self.show_selected(ui);
    }

    fn propose_name(&self, ui: &AppWindow) {
        if !self.named {
            let name = shows::proposed_name(&self.library, &self.console_show);
            ui.global::<ShowsPage>().set_new_name(name.into());
        }
    }
}

/// Reads the library again, keeping what is selected when it is still there.
pub fn refresh(ui: &AppWindow, shows_dir: &Path) {
    let vault = vault(ui, shows_dir);
    with_mut(ui, |state| {
        state.library = shows::list(shows_dir);
        state.backups = shows::list(vault.dir());
        let log = backups::read_log(&vault);
        state.needed = log.as_ref().map(|l| l.backup.clone());
        state.restored = log.as_ref().map(|l| l.show.clone()).unwrap_or_default();
        if state.current().is_none() {
            state.selected = state.library.first().map(|s| s.path.clone());
        }
        state.show_library(ui);
        state.propose_name(ui);
        let panel = ui.global::<ShowRestore>();
        panel.set_can_undo(log.is_some());
        if let Some(log) = log {
            let date =
                state.find(&log.backup).map(|b| tr!(" on {date}", date = b.date())).unwrap_or_default();
            panel.set_undo_partial(!log.complete);
            panel.set_undo_text(match log.complete {
                true => tr!("{show} was restored{date}.", show = log.show, date = date),
                false => tr!("The restore of {show}{date} stopped before its end. The console may hold a part of it only.", show = log.show, date = date),
            }
            .into());
        }
    });
}

/// A show was saved: it becomes the selected one, ready to be renamed and annotated.
pub fn saved(ui: &AppWindow, path: &Path, shows_dir: &Path) {
    with_mut(ui, |state| {
        state.selected = Some(path.to_path_buf());
        state.just_saved = state.selected.clone();
        state.named = false;
        state.query.clear();
    });
    refresh(ui, shows_dir);
}

/// Follows the console: its current show, and the ones it lists.
pub fn apply(ui: &AppWindow, tree: &Arc<Node>) {
    with_mut(ui, |state| {
        state.tree = Some(tree.clone());
        let name = view::show_name(tree);
        let page = ui.global::<ShowsPage>();
        if state.console_show != name {
            page.set_console_show(name.as_str().into());
            state.console_show = name;
            state.propose_name(ui);
        }
        let stored: Vec<SharedString> = console::read(tree)
            .map(|s| s.stored)
            .unwrap_or_default()
            .iter()
            .filter_map(|show| show.properties.iter().find(|(key, _)| key.to_lowercase().ends_with("name")))
            .map(|(_, name)| name.as_str().into())
            .collect();
        use slint::Model;
        if !page.get_console_shows().iter().eq(stored.iter().cloned()) {
            page.set_console_shows(model(stored));
        }
    });
}

// ---- The plan

fn subject_of(step: &Step) -> Subject {
    (step.category, step.subject().cloned().unwrap_or_else(|| ItemRef::Other(step.title.clone())))
}

const EFFECTS_OF_A_PAD: &str = " effects";

/// A change as listed under its subject.
fn line(step: &Step) -> String {
    if step.category == Category::Pads && step.title.ends_with(EFFECTS_OF_A_PAD) {
        labels::sentence("Effects", &step.change())
    } else {
        step.change()
    }
}

/// A channel as a chip shows it: its number and its colour on the console now.
fn chip(strips: &[view::StripState], channel: usize) -> (SharedString, Color, bool) {
    match strips.get(channel) {
        Some(s) => (s.label.as_str().into(), rgb(s.colour.unwrap_or(0)), s.colour.is_some()),
        None => ((channel + 1).to_string().into(), rgb(0), false),
    }
}

/// What a change touches: its channel, when it is about one, then the change in words.
fn touch_of(step: &Step, strips: &[view::StripState]) -> RestoreTouch {
    let channel = step.items.iter().find_map(|item| match item {
        ItemRef::Channel(c) => Some(*c),
        _ => None,
    });
    match channel {
        Some(c) => {
            let (label, colour, has_colour) = chip(strips, c);
            RestoreTouch { label, colour, has_colour, text: step.change().into() }
        }
        None => RestoreTouch {
            label: SharedString::new(),
            colour: rgb(0),
            has_colour: false,
            text: step.description.as_str().into(),
        },
    }
}

/// How many channels, pads and outputs `subjects` holds, in words.
fn breakdown(subjects: &BTreeSet<Subject>) -> String {
    let of = |category: Category| subjects.iter().filter(|(c, _)| *c == category).count();
    let mut parts = Vec::new();
    if of(Category::Channels) > 0 {
        parts.push(trn!("{n} channel", "{n} channels", of(Category::Channels)));
    }
    if of(Category::Pads) > 0 {
        parts.push(trn!("{n} pad", "{n} pads", of(Category::Pads)));
    }
    if of(Category::Mixes) > 0 {
        parts.push(trn!("{n} output", "{n} outputs", of(Category::Mixes)));
    }
    if of(Category::Processing) > 0 {
        parts.push(tr!("the effects"));
    }
    if of(Category::Screen) > 0 {
        parts.push(tr!("the screen"));
    }
    if of(Category::Other) > 0 {
        parts.push(tr!("the system settings"));
    }
    joined(&parts)
}

fn unknown_lines(list: &[NotRestorable]) -> ModelRc<SharedString> {
    strings(list.iter().filter(|n| n.unclassified).map(|n| n.what.clone()))
}

fn known_lines(list: &[NotRestorable]) -> ModelRc<RestoreSkipped> {
    model(
        list.iter()
            .filter(|n| !n.unclassified)
            .map(|n| RestoreSkipped { what: n.what.as_str().into(), reason: n.reason.as_str().into() })
            .collect(),
    )
}

impl State {
    fn steps(&self) -> impl Iterator<Item = &Step> {
        self.comparison.iter().flat_map(|c| c.plan.steps.iter().chain(&c.plan.dangerous))
    }

    /// What the restore would write: the chosen changes whose every danger is allowed.
    fn writable(&self) -> impl Iterator<Item = &Step> {
        self.steps().filter(|s| {
            self.chosen.contains(&subject_of(s)) && s.dangers.iter().all(|d| self.allowed.contains(d))
        })
    }

    /// The subjects of the plan, in the order of their rows: a row is known by its place here.
    fn subjects(&self) -> Vec<Subject> {
        self.steps().map(subject_of).collect::<BTreeSet<_>>().into_iter().collect()
    }

    fn selection(&self) -> Selection {
        if self.subjects().iter().all(|s| self.chosen.contains(s)) {
            Selection::all()
        } else {
            Selection::of_subjects(self.chosen.iter().cloned())
        }
    }

    fn show_plan(&self, ui: &AppWindow) {
        let panel = ui.global::<ShowRestore>();
        let Some(comparison) = &self.comparison else { return };
        let plan = &comparison.plan;
        let applying = panel.get_can_apply();
        let subjects = self.subjects();
        let mut categories: Vec<RestoreCategory> = Vec::new();
        for (index, category) in Category::ALL.iter().enumerate() {
            let mut items = Vec::new();
            for (id, subject) in subjects.iter().enumerate().filter(|(_, s)| s.0 == *category) {
                let own = |s: &&Step| subject_of(s) == *subject;
                let named: Vec<&Step> = self.steps().filter(own).collect();
                let title = named
                    .iter()
                    .map(|s| s.title.as_str())
                    .min_by_key(|t| (t.ends_with(EFFECTS_OF_A_PAD), t.len()))
                    .unwrap_or_default();
                items.push(RestoreItem {
                    id: id as i32,
                    title: title.trim_end_matches(EFFECTS_OF_A_PAD).into(),
                    lines: strings(plan.steps.iter().filter(own).map(line)),
                    held: plan.dangerous.iter().filter(own).count() as i32,
                    chosen: self.chosen.contains(subject),
                });
            }
            if !items.is_empty() {
                let chosen = items.iter().all(|i| i.chosen);
                categories.push(RestoreCategory { category: index as i32, items: model(items), chosen });
            }
        }
        panel.set_categories(model(categories));
        let strips = self.tree.as_ref().map(|tree| view::strips(tree)).unwrap_or_default();
        let risks = Danger::ALL
            .iter()
            .enumerate()
            .filter(|(_, d)| plan.raising(**d).next().is_some())
            .map(|(kind, d)| RestoreRisk {
                kind: kind as i32,
                title: d.label().into(),
                reason: tr!("{reason}.", reason = capitalised(&d.reason())).into(),
                lines: strings(plan.raising(*d).map(|s| s.description.clone())),
                touches: model(plan.raising(*d).map(|s| touch_of(s, &strips)).collect()),
                allowed: self.allowed.contains(d),
            })
            .collect();
        panel.set_risks(model(risks));
        panel.set_hands(model(
            plan.faders
                .iter()
                .map(|f| {
                    let (label, colour, has_colour) = chip(&strips, f.strip);
                    RestoreHand {
                        label,
                        colour,
                        has_colour,
                        now: shows::decibels(f.current).into(),
                        target: shows::decibels(f.target).into(),
                    }
                })
                .collect(),
        ));
        let (strip_marks, pad_marks) = marks::of_plan(plan, |s| self.chosen.contains(&subject_of(s)));
        panel.set_strip_marks(model(strip_marks));
        panel.set_pad_marks(model(pad_marks));

        let writable = self.writable().count();
        let touched: BTreeSet<Subject> = self.writable().map(subject_of).collect();
        let held =
            plan.dangerous.iter().filter(|s| s.dangers.iter().any(|d| !self.allowed.contains(d))).count();
        panel.set_change_count(writable as i32);
        let changes = trn!(
            "{n} change on {breakdown}.",
            "{n} changes on {breakdown}.",
            writable,
            breakdown = breakdown(&touched)
        );
        panel.set_summary(
            match (applying, writable) {
                (_, 0) if plan.steps.is_empty() && plan.dangerous.is_empty() => {
                    if !plan.faders.is_empty() || plan.not_restorable.iter().any(|n| !n.unclassified) {
                        tr!("Nothing to write. What differs cannot be written from here.")
                    } else if panel.get_with_console() {
                        tr!("The console is as in this show.")
                    } else {
                        tr!("These two shows hold the same setup.")
                    }
                    .into()
                }
                (true, 0) if held > 0 => tr!("Nothing is restored without your agreement.").into(),
                (true, 0) => tr!("Nothing is chosen.").into(),
                _ => changes,
            }
            .into(),
        );
        let mut aside = Vec::new();
        if applying {
            if held > 0 {
                aside.push(trn!("{n} change needs your agreement", "{n} changes need your agreement", held));
            }
            if !plan.faders.is_empty() {
                aside.push(trn!(
                    "{n} fader is to move by hand",
                    "{n} faders are to move by hand",
                    plan.faders.len()
                ));
            }
            let known = plan.not_restorable.iter().filter(|n| !n.unclassified).count();
            if known > 0 {
                aside.push(trn!(
                    "{n} thing stays as on the console",
                    "{n} things stay as on the console",
                    known
                ));
            }
        }
        panel.set_aside(
            if aside.is_empty() { String::new() } else { tr!("{items}.", items = joined(&aside)) }.into(),
        );
    }
}

fn capitalised(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |c| c.to_uppercase().chain(chars).collect())
}

/// Opens the panel on a comparison. Nothing is sent to the console.
pub fn show_comparison(
    ui: &AppWindow,
    path: &Path,
    purpose: Purpose,
    result: Result<Box<Comparison>, String>,
) {
    open_comparison(ui, path, purpose == Purpose::Restore, None, result);
}

fn open_comparison(
    ui: &AppWindow,
    path: &Path,
    applying: bool,
    other: Option<&str>,
    result: Result<Box<Comparison>, String>,
) {
    let panel = ui.global::<ShowRestore>();
    panel.set_path(path.to_string_lossy().as_ref().into());
    panel.set_can_apply(applying);
    panel.set_with_console(other.is_none());
    panel.set_other_name(other.unwrap_or_default().into());
    panel.set_finished(false);
    panel.set_undoing(false);
    panel.set_details(ui.global::<Ui>().get_advanced());
    panel.set_open(true);
    let (comparison, error) = match result {
        Ok(comparison) => (comparison, String::new()),
        Err(e) => {
            let nothing = Comparison { name: String::new(), plan: restore::Plan::default() };
            (Box::new(nothing), tr!("The show could not be compared: {error}.", error = e))
        }
    };
    panel.set_error(error.into());
    let plan = &comparison.plan;
    panel.set_faders(strings(plan.faders.iter().map(|f| {
        let (now, target) = (shows::decibels(f.current), shows::decibels(f.target));
        match applying {
            true => {
                tr!("{label}: move to {target}, now at {now}", label = f.label, target = target, now = now)
            }
            false => labels::sentence(&f.label, &labels::change("Level", &now, &target)),
        }
    })));
    panel.set_not_restorable(known_lines(&plan.not_restorable));
    panel.set_unknown(unknown_lines(&plan.not_restorable));
    let (show, console) =
        plan.firmware.as_ref().map(|f| (f.show.as_str(), f.console.as_str())).unwrap_or_default();
    let (show, console) = if applying { (show, console) } else { (console, show) };
    panel.set_show_firmware(show.into());
    panel.set_console_firmware(console.into());
    panel.set_redacted(plan.redacted as i32);
    with_mut(ui, |state| {
        let named = state.find(path).map(title).unwrap_or_else(|| comparison.name.clone());
        panel.set_show_name(named.into());
        state.comparison = Some(comparison);
        state.allowed = if applying { BTreeSet::new() } else { Danger::ALL.into_iter().collect() };
        state.chosen = state.steps().map(subject_of).collect();
        state.show_plan(ui);
    });
}

fn compare_files(ui: &AppWindow, first: &Path, second: &Path) {
    let Some((older, newer, name)) = with(ui, |state| {
        let (a, b) = (state.find(first)?, state.find(second)?);
        let (older, newer) = if a.exported_at <= b.exported_at { (a, b) } else { (b, a) };
        Some((older.path.clone(), newer.path.clone(), title(newer)))
    }) else {
        return;
    };
    let result = shows::compare_files(&older, &newer).map(Box::new);
    open_comparison(ui, &older, false, Some(&name), result);
}

// ---- The restore

fn started(ui: &AppWindow, controls: Controls, undoing: bool) {
    with_mut(ui, |state| {
        state.controls = controls;
        state.stages.clear();
    });
    let panel = ui.global::<ShowRestore>();
    panel.set_pending(true);
    panel.set_open(true);
    panel.set_finished(false);
    panel.set_undoing(undoing);
    panel.set_paused(false);
    panel.set_cancelling(false);
    panel.set_phase(0);
    panel.set_progress(0.0);
    panel.set_written(0);
    panel.set_planned(0);
    panel.set_stages(ModelRc::default());
}

impl State {
    fn mark(&mut self, stage: Stage, to: RestoreStageState, differing: usize) {
        match self.stages.iter_mut().find(|(s, ..)| *s == stage) {
            Some(row) => (row.1, row.2) = (to, differing),
            None => {
                self.stages.push((stage, to, differing));
                self.stages.sort_by_key(|(s, ..)| *s);
            }
        }
    }

    fn show_stages(&self, ui: &AppWindow) {
        let rows = self
            .stages
            .iter()
            .map(|(stage, state, differing)| RestoreStage {
                stage: *stage as i32,
                state: *state,
                differing: *differing as i32,
            })
            .collect();
        ui.global::<ShowRestore>().set_stages(model(rows));
    }
}

/// Follows a running restore or undo.
pub fn show_progress(ui: &AppWindow, progress: &Progress) {
    let panel = ui.global::<ShowRestore>();
    with_mut(ui, |state| match progress {
        Progress::Syncing => panel.set_phase(1),
        Progress::SavingBackup => panel.set_phase(2),
        Progress::Started { stages, writes } => {
            stages.iter().for_each(|s| state.mark(*s, RestoreStageState::Waiting, 0));
            state.show_stages(ui);
            panel.set_planned(*writes as i32);
        }
        Progress::StageStarted { stage, .. } => {
            state.mark(*stage, RestoreStageState::Writing, 0);
            state.show_stages(ui);
            panel.set_stage(*stage as i32);
            panel.set_phase(3);
        }
        Progress::Written { done, total } => {
            panel.set_written(*done as i32);
            panel.set_planned(*total as i32);
            panel.set_progress(*done as f32 / (*total).max(1) as f32);
        }
        Progress::Verifying { stage } => {
            state.mark(*stage, RestoreStageState::Checking, 0);
            state.show_stages(ui);
            panel.set_stage(*stage as i32);
            panel.set_phase(4);
        }
        Progress::Verified { stage, differing } => {
            let to = if *differing == 0 { RestoreStageState::Done } else { RestoreStageState::Differs };
            state.mark(*stage, to, *differing);
            state.show_stages(ui);
        }
        Progress::Paused => panel.set_paused(true),
        Progress::Resumed => panel.set_paused(false),
    });
}

/// Shows what a restore or an undo really did, and offers the undo wherever the user is.
pub fn show_outcome(ui: &AppWindow, outcome: &RestoreOutcome, shows_dir: &Path) {
    refresh(ui, shows_dir);
    let panel = ui.global::<ShowRestore>();
    let stopped = outcome.problem.is_some() && outcome.written > 0;
    let planned = panel.get_planned();
    with_mut(ui, |state| {
        for row in &mut state.stages {
            if matches!(row.1, RestoreStageState::Writing | RestoreStageState::Checking) {
                row.1 = RestoreStageState::Stopped;
            }
        }
        state.show_stages(ui);
        state.comparison = None;
    });
    let standing = match (stopped, outcome.checked) {
        (false, _) => String::new(),
        (true, checked) => {
            let read = if checked {
                tr!("What is listed below was read from the console after that.")
            } else {
                tr!("The console could not be read after that, so the lists below may be out of date.")
            };
            let next = if outcome.can_undo {
                tr!("You can go back to how it was before, or restore again to finish.")
            } else {
                tr!("You can restore again to finish.")
            };
            let sent = tr!(
                "{written} of {planned} messages were sent.",
                written = outcome.written,
                planned = planned
            );
            format!("{sent} {read} {next}")
        }
    };
    panel.set_pending(false);
    panel.set_paused(false);
    panel.set_cancelling(false);
    panel.set_open(true);
    panel.set_finished(true);
    panel.set_undoing(outcome.undo);
    panel.set_error(SharedString::new());
    panel.set_outcome(outcome.headline().into());
    panel.set_outcome_good(outcome.verified);
    panel.set_stopped(stopped);
    panel.set_standing(standing.into());
    if !outcome.show.is_empty() {
        panel.set_show_name(outcome.show.as_str().into());
    }
    panel.set_not_applied(strings(outcome.remaining.iter().cloned()));
    panel.set_not_allowed(strings(outcome.declined.iter().cloned()));
    panel.set_by_hand(strings(outcome.by_hand.iter().cloned()));
    panel.set_not_restorable(known_lines(&outcome.not_restorable));
    panel.set_unknown(unknown_lines(&outcome.not_restorable));
    let kind = match (&outcome.problem, outcome.verified) {
        (Some(_), _) => ToastKind::Error,
        (None, true) => ToastKind::Success,
        (None, false) => ToastKind::Warning,
    };
    let state = ui.global::<Ui>();
    ui.set_message(outcome.headline().into());
    if outcome.can_undo && !outcome.undo {
        crate::pages::notify_action(
            ui,
            crate::pages::ToastOwner::Shows,
            kind,
            &outcome.headline(),
            &undo_action(),
        );
    } else {
        state.invoke_notify(kind, outcome.headline().into());
    }
}

/// The connection ended: nothing runs any more.
pub fn disconnected(ui: &AppWindow) {
    ui.global::<ShowRestore>().set_pending(false);
}

// ---- Wiring

/// Runs `work`, then `done` with its result on the interface thread.
fn run<R: Send + 'static>(
    ui: &AppWindow,
    background: bool,
    work: impl FnOnce() -> R + Send + 'static,
    done: impl FnOnce(&AppWindow, R) + Send + 'static,
) {
    if !background {
        return done(ui, work());
    }
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let result = work();
        let _ = weak.upgrade_in_event_loop(move |ui| done(&ui, result));
    });
}

fn imported(ui: &AppWindow, shows_dir: &Path, result: Result<PathBuf, String>) {
    match result {
        Ok(path) => {
            with_mut(ui, |s| s.selected = Some(path));
            refresh(ui, shows_dir);
            say(ui, ToastKind::Success, tr!("Show imported."));
        }
        Err(e) => say(ui, ToastKind::Error, tr!("The file could not be imported: {error}.", error = e)),
    }
}

fn exported(ui: &AppWindow, destination: &Path, result: Result<(), String>) {
    match result {
        Ok(()) => say(ui, ToastKind::Success, tr!("Show exported to {file}.", file = destination.display())),
        Err(e) => say(ui, ToastKind::Error, tr!("The show could not be exported: {error}.", error = e)),
    }
}

/// The container asked for by the name of the destination.
fn container(destination: &Path) -> Option<bool> {
    use openstentor_device::snapshot::{ARCHIVE_EXTENSION, JSON_EXTENSION};
    match destination.extension()?.to_str()? {
        ARCHIVE_EXTENSION => Some(true),
        JSON_EXTENSION => Some(false),
        _ => None,
    }
}

fn wire_library(ui: &AppWindow, setup: &Rc<Setup>, send: &Rc<dyn Fn(Command)>) {
    let page = ui.global::<ShowsPage>();
    page.set_can_browse(setup.picker.is_some());
    let s = send.clone();
    let weak = ui.as_weak();
    page.on_save(move || {
        let Some(ui) = weak.upgrade() else { return };
        let name = ui.global::<ShowsPage>().get_new_name().trim().to_string();
        s(Command::SaveShowWith(SaveShow {
            name: (!name.is_empty()).then_some(name),
            ..SaveShow::default()
        }));
    });
    let weak = ui.as_weak();
    page.on_name_edited(move |text| with_mut(&weak, |s| s.named = !text.trim().is_empty()));
    let weak = ui.as_weak();
    page.on_search(move |text| {
        let Some(ui) = weak.upgrade() else { return };
        with_mut(&ui, |s| {
            s.query = text.to_string();
            s.show_library(&ui);
        });
    });
    let weak = ui.as_weak();
    page.on_select(move |path| {
        let Some(ui) = weak.upgrade() else { return };
        let path = PathBuf::from(path.as_str());
        match with_mut(&ui, |s| s.comparing.take()) {
            Some(first) => {
                ui.global::<ShowsPage>().set_comparing(SharedString::new());
                if first != path {
                    compare_files(&ui, &first, &path);
                }
            }
            None => with_mut(&ui, |s| {
                s.selected = Some(path);
                s.show_selected(&ui);
            }),
        }
    });
    let weak = ui.as_weak();
    page.on_compare_with_another(move || {
        let Some(ui) = weak.upgrade() else { return };
        with_mut(&ui, |s| {
            s.comparing = s.selected.clone();
            let name = s.current().map(title).unwrap_or_default();
            ui.global::<ShowsPage>().set_comparing(name.into());
        });
    });
    let weak = ui.as_weak();
    page.on_stop_comparing(move || {
        let Some(ui) = weak.upgrade() else { return };
        with_mut(&ui, |s| s.comparing = None);
        ui.global::<ShowsPage>().set_comparing(SharedString::new());
    });
    let (weak, dir) = (ui.as_weak(), setup.shows_dir.clone());
    page.on_open_folder(move || {
        let Some(ui) = weak.upgrade() else { return };
        if let Err(e) = crate::paths::open_folder(&dir) {
            say(
                &ui,
                ToastKind::Error,
                tr!("{file} could not be opened: {error}", file = dir.display(), error = e),
            );
        }
    });

    let on_selected = |change: fn(&AppWindow, &Setup, &Path)| {
        let (weak, setup) = (ui.as_weak(), setup.clone());
        move || {
            let selected = with(&weak, |s| s.selected.clone());
            if let (Some(ui), Some(path)) = (weak.upgrade(), selected) {
                change(&ui, &setup, &path);
            }
        }
    };
    page.on_duplicate(on_selected(|ui, setup, path| match shows::duplicate(path) {
        Ok(copy) => {
            with_mut(ui, |s| s.selected = Some(copy));
            refresh(ui, &setup.shows_dir);
            say(ui, ToastKind::Success, tr!("Show duplicated."));
        }
        Err(e) => say(ui, ToastKind::Error, tr!("The show could not be duplicated: {error}.", error = e)),
    }));
    page.on_keep(on_selected(|ui, setup, path| {
        let name = with(ui, |s| {
            let base = s.find(path).map(|b| b.name.clone()).unwrap_or_default();
            shows::proposed_name(&s.library, &base)
        });
        match shows::keep_backup(path, &setup.shows_dir, &name) {
            Ok(kept) => {
                with_mut(ui, |s| s.selected = Some(kept));
                refresh(ui, &setup.shows_dir);
                say(ui, ToastKind::Success, tr!("Backup kept as {name}.", name = name));
            }
            Err(e) => say(ui, ToastKind::Error, tr!("The backup could not be kept: {error}.", error = e)),
        }
    }));
    page.on_trash(on_selected(|ui, setup, path| {
        let needed = backups::read_log(&vault(ui, &setup.shows_dir)).is_some_and(|l| l.backup == path);
        if needed {
            return say(ui, ToastKind::Warning, tr!("Undo goes back to this backup, so it stays here."));
        }
        match shows::delete(path, setup.trash.as_ref()) {
            Ok(()) => {
                with_mut(ui, |s| s.selected = None);
                refresh(ui, &setup.shows_dir);
                say(ui, ToastKind::Success, tr!("Show moved to the trash."));
            }
            Err(e) => say(
                ui,
                ToastKind::Error,
                tr!("The show could not be moved to the trash: {error}.", error = e),
            ),
        }
    }));
    page.on_add_sounds(on_selected(|ui, setup, path| {
        let (path, sounds, dir) = (path.to_path_buf(), setup.sounds_dir.clone(), setup.shows_dir.clone());
        let before = with(ui, |s| s.find(&path).map_or(0, |s| s.sounds));
        let trash = setup.trash.clone();
        let work = move |trash: &dyn Trash| shows::add_sounds(&path, &sounds, trash);
        let done = move |ui: &AppWindow, result: Result<(PathBuf, shows::Attached), String>| match result {
            Ok((path, attached)) => {
                let text = match (attached.stored, attached.too_large.len()) {
                    (n, 0) if n <= before => {
                        tr!(
                            "OpenStentor has no copy of the missing sounds. Open the pads on the Pads page first."
                        )
                    }
                    (n, 0) => trn!("{n} sound is in the file.", "{n} sounds are in the file.", n),
                    (_, large) => {
                        trn!("{n} sound is too large for a show file.", "{n} sounds are too large for a show file.", large)
                    }
                };
                let kind = if attached.stored > before { ToastKind::Success } else { ToastKind::Warning };
                with_mut(ui, |s| {
                    if s.just_saved.is_some() && s.just_saved == s.selected {
                        s.just_saved = Some(path.clone());
                    }
                    s.selected = Some(path);
                });
                refresh(ui, &dir);
                say(ui, kind, text);
            }
            Err(e) => say(ui, ToastKind::Error, tr!("The sounds could not be stored: {error}.", error = e)),
        };
        if setup.background {
            run(ui, true, move || work(&shows::DesktopTrash), done);
        } else {
            done(ui, work(trash.as_ref()));
        }
    }));
    page.on_add_passwords(on_selected(|ui, setup, path| {
        let tree = with(ui, |s| s.tree.clone().filter(|_| s.just_saved.as_deref() == Some(path)));
        let Some(tree) = tree else { return };
        let result = shows::add_credentials(path, &tree);
        refresh(ui, &setup.shows_dir);
        match result {
            Ok(_) => say(ui, ToastKind::Success, tr!("Passwords kept in the file.")),
            Err(e) => {
                say(ui, ToastKind::Error, tr!("The passwords could not be stored: {error}.", error = e))
            }
        }
    }));

    let edited = |change: fn(&WeakWindow, &Path, &str) -> Result<PathBuf, String>| {
        let (weak, setup) = (ui.as_weak(), setup.clone());
        move |text: SharedString| {
            let selected = with(&weak, |s| s.selected.clone());
            let (Some(ui), Some(path)) = (weak.upgrade(), selected) else { return };
            match change(&weak, &path, &text) {
                Ok(moved) => with_mut(&ui, |s| {
                    if s.just_saved.as_deref() == Some(&path) {
                        s.just_saved = Some(moved.clone());
                    }
                    s.selected = Some(moved);
                }),
                Err(e) => {
                    say(&ui, ToastKind::Error, tr!("The show could not be changed: {error}.", error = e))
                }
            }
            refresh(&ui, &setup.shows_dir);
        }
    };
    page.on_rename(edited(|_, path, name| shows::rename(path, name).map_err(|e| e.to_string())));
    fn of(at: &impl At, path: &Path) -> Result<ShowInfo, String> {
        with(at, |s| s.find(path).cloned()).ok_or_else(|| tr!("it is not there any more").into())
    }
    page.on_annotate(edited(|at, path, notes| {
        let tags = of(at, path)?.tags;
        shows::set_notes(path, notes, &tags).map(|()| path.to_path_buf()).map_err(|e| e.to_string())
    }));
    page.on_tag(edited(|at, path, tags| {
        let notes = of(at, path)?.notes;
        let tags: Vec<String> = tags.split(',').map(|t| t.trim().to_string()).collect();
        shows::set_notes(path, &notes, &tags).map(|()| path.to_path_buf()).map_err(|e| e.to_string())
    }));

    let (weak, s) = (ui.as_weak(), setup.clone());
    page.on_import(move |typed| {
        let Some(ui) = weak.upgrade() else { return };
        let (typed, dir) = (PathBuf::from(typed.trim()), s.shows_dir.clone());
        if !typed.as_os_str().is_empty() {
            return imported(&ui, &dir, shows::import(&typed, &dir));
        }
        let Some(picker) = s.picker.clone() else { return };
        let into = dir.clone();
        let work = move || picker.ask_one(&Request::OpenShow).map(|source| shows::import(&source, &into));
        run(&ui, s.background, work, move |ui, result| {
            if let Some(result) = result {
                imported(ui, &dir, result);
            }
        });
    });
    let (weak, s) = (ui.as_weak(), setup.clone());
    page.on_export(move |typed| {
        let selected = with(&weak, |s| s.selected.clone());
        let (Some(ui), Some(path)) = (weak.upgrade(), selected) else { return };
        let typed = PathBuf::from(typed.trim());
        if !typed.as_os_str().is_empty() {
            return exported(&ui, &typed, shows::export(&path, &typed, container(&typed)));
        }
        let Some(picker) = s.picker.clone() else { return };
        let work = move || {
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("show.osshow");
            let to = picker.ask_one(&Request::SaveShow { name: name.into() })?;
            let result = shows::export(&path, &to, container(&to));
            Some((to, result))
        };
        run(&ui, s.background, work, |ui, result| {
            if let Some((to, result)) = result {
                exported(ui, &to, result);
            }
        });
    });
}

fn wire_restore(ui: &AppWindow, send: &Rc<dyn Fn(Command)>) {
    let panel = ui.global::<ShowRestore>();
    let s = send.clone();
    panel.on_compare(move |path, restore| {
        let purpose = if restore { Purpose::Restore } else { Purpose::Compare };
        s(Command::CompareShow { path: PathBuf::from(path.as_str()), purpose });
    });
    let weak = ui.as_weak();
    let change = move |change: &dyn Fn(&mut State)| {
        let Some(ui) = weak.upgrade() else { return };
        with_mut(&ui, |s| {
            change(s);
            s.show_plan(&ui);
        });
    };
    let c = change.clone();
    panel.on_allow(move |kind, allowed| {
        let danger = usize::try_from(kind).ok().and_then(|k| Danger::ALL.get(k)).copied();
        c(&|s| {
            match (danger, allowed) {
                (Some(d), true) => s.allowed.insert(d),
                (Some(d), false) => s.allowed.remove(&d),
                (None, _) => false,
            };
        });
    });
    let c = change.clone();
    panel.on_choose(move |id, chosen| {
        c(&|s| {
            let subject = usize::try_from(id).ok().and_then(|id| s.subjects().into_iter().nth(id));
            match (subject, chosen) {
                (Some(subject), true) => s.chosen.insert(subject),
                (Some(subject), false) => s.chosen.remove(&subject),
                (None, _) => false,
            };
        });
    });
    panel.on_choose_category(move |category, chosen| {
        let category = usize::try_from(category).ok().and_then(|c| Category::ALL.get(c)).copied();
        change(&|s| {
            for subject in s.subjects().into_iter().filter(|(c, _)| Some(*c) == category) {
                if chosen {
                    s.chosen.insert(subject);
                } else {
                    s.chosen.remove(&subject);
                }
            }
        });
    });
    let (weak, s) = (ui.as_weak(), send.clone());
    panel.on_confirm(move |path| {
        let Some(ui) = weak.upgrade() else { return };
        if !ui.global::<UnderTest>().get_restore() {
            return;
        }
        let mut job = RestoreJob::new(PathBuf::from(path.as_str()));
        with(&ui, |state| {
            job.options = Options { allow: state.allowed.clone(), ..Options::default() };
            job.selection = state.selection();
        });
        if ui.global::<ShowRestore>().get_slow() {
            job.pace = SLOW;
        }
        started(&ui, job.controls.clone(), false);
        s(Command::Restore(Box::new(job)));
    });
    let weak = ui.as_weak();
    panel.on_pause(move |pause| {
        let Some(ui) = weak.upgrade() else { return };
        with(&ui, |s| if pause { s.controls.pause() } else { s.controls.resume() });
        ui.global::<ShowRestore>().set_paused(pause);
    });
    let weak = ui.as_weak();
    panel.on_cancel(move || {
        with(&weak, |s| s.controls.cancel());
        if let Some(ui) = weak.upgrade() {
            ui.global::<ShowRestore>().set_cancelling(true);
        }
    });
    let (weak, s) = (ui.as_weak(), send.clone());
    panel.on_undo(move || {
        let Some(ui) = weak.upgrade() else { return };
        let controls = Controls::new();
        started(&ui, controls.clone(), true);
        let restored = with(&ui, |s| s.restored.clone());
        ui.global::<ShowRestore>().set_show_name(restored.into());
        s(Command::UndoRestore(Box::new(controls)));
    });
    let weak = ui.as_weak();
    panel.on_close(move || {
        let Some(ui) = weak.upgrade() else { return };
        with_mut(&ui, |s| s.comparison = None);
        let panel = ui.global::<ShowRestore>();
        panel.set_open(false);
        panel.set_finished(false);
    });
    crate::pages::on_toast_action(ui, crate::pages::ToastOwner::Shows, move |ui| {
        let ours = ui.global::<Ui>().get_toast_action().as_str() == undo_action();
        if ours && ui.global::<ShowRestore>().get_can_undo() {
            ui.set_page(crate::cli::Page::Shows.index());
            ui.global::<ShowRestore>().set_ask_undo(true);
        }
    });
}

/// Connects the page to the files of `setup` and to the console behind `send`. A restore only
/// ever leaves through [`Command::Restore`], an undo through [`Command::UndoRestore`].
pub fn wire(ui: &AppWindow, setup: Setup, send: impl Fn(Command) + 'static) {
    let setup = Rc::new(setup);
    let send: Rc<dyn Fn(Command)> = Rc::new(send);
    wire_library(ui, &setup, &send);
    wire_restore(ui, &send);
    refresh(ui, &setup.shows_dir);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_and_lists_read_like_sentences() {
        assert_eq!(joined(&["a".into(), "b".into(), "c".into()]), "a, b and c");
        assert_eq!(capitalised("48 V can hurt"), "48 V can hurt");
        let subjects = BTreeSet::from([
            (Category::Channels, ItemRef::Channel(0)),
            (Category::Channels, ItemRef::Channel(1)),
            (Category::Pads, ItemRef::Pad(3)),
            (Category::Screen, ItemRef::Screen),
        ]);
        assert_eq!(breakdown(&subjects), "2 channels, 1 pad and the screen");
    }

    #[test]
    fn the_container_follows_the_name_of_the_file() {
        assert_eq!(container(Path::new("/x/a.osshow")), Some(true));
        assert_eq!(container(Path::new("/x/a.json")), Some(false));
        assert_eq!(container(Path::new("/x/a")), None);
    }

    #[test]
    fn sizes_are_short() {
        assert_eq!(size_text(1), "1 kB");
        assert_eq!(size_text(2_560_000), "2.6 MB");
    }
}
