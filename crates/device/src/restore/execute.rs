//! Sends a restore to the console, stage by stage, and proves what was applied.
//!
//! The console does not echo the writes it receives, so the local mirror always agrees with what
//! was sent and proves nothing. To check, a new session handshake is sent on the interface that
//! is already open and the console answers with its whole state ([`resync`]); the interface is
//! never closed. Only a state received that way is ever compared with the show.
//!
//! The console keeps living while a restore runs: someone may press a pad or edit the board.
//! Everything it sends is processed before each write, each write is placed on the state known at
//! that moment ([`Write::compile`]), and any change of structure ends the current plan: the whole
//! state is read again and the stage is planned from it.

use openstentor_i18n::tr;
use std::collections::BTreeSet;
use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use openstentor_protocol::usb::{self, REPORT_SIZE};
use openstentor_protocol::{Change, Node, Value};

use super::classify;
use super::target::{Blocked, Target, Write, is_linked, key_of, place};
use super::{
    FaderMove, ItemRef, NotRestorable, Options, Plan, References, Selection, Stage, Step, plan_from,
};
use crate::guard::{Permit, Refusal};
use crate::pads::{self, NewPad, PadType};
use crate::reconnect::Reason;
use crate::recordings;
use crate::session::{Event, Session, SessionError};
use crate::snapshot::{ExportOptions, Show};
use crate::transport::{Transport, is_disconnect};

const POLL: Duration = Duration::from_millis(20);
const PAUSE_POLL: Duration = Duration::from_millis(50);
/// Times a stage is planned again because the console changed under it.
const MAX_REPLANS: usize = 20;
/// Times the restore goes back to the structure stage because the board changed later on.
const MAX_RESTARTS: usize = 3;
/// A change of structure this soon after a write may have crossed it on the wire.
const CROSSING: Duration = Duration::from_millis(500);

/// Pause and cancel switches, shared with whoever drives the restore.
#[derive(Clone, Debug, Default)]
pub struct Controls {
    paused: Arc<AtomicBool>,
    cancelled: Arc<AtomicBool>,
}

impl Controls {
    pub fn new() -> Controls {
        Controls::default()
    }

    /// Holds the restore before its next write.
    pub fn pause(&self) {
        self.paused.store(true, Ordering::SeqCst);
    }

    pub fn resume(&self) {
        self.paused.store(false, Ordering::SeqCst);
    }

    /// Stops the restore before its next write. What was written stays written.
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
    }

    pub fn is_paused(&self) -> bool {
        self.paused.load(Ordering::SeqCst)
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
    }
}

/// How fast writes are sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pace {
    /// Minimum time between two writes.
    pub write_gap: Duration,
    /// Rest after a stage has been checked, before the next one starts.
    pub stage_gap: Duration,
    /// How long to wait for the console to answer a new handshake.
    pub sync_timeout: Duration,
    /// How long to wait for what the console does by itself after a write (removing the effects
    /// of a pad, freeing a mix cell).
    pub reaction: Duration,
}

impl Pace {
    /// What a real console gets: one write every 15 ms.
    pub const CAREFUL: Pace = Pace {
        write_gap: Duration::from_millis(15),
        stage_gap: Duration::from_millis(400),
        sync_timeout: Duration::from_secs(5),
        reaction: Duration::from_secs(1),
    };

    /// No waiting, for the simulated console.
    pub const INSTANT: Pace = Pace {
        write_gap: Duration::ZERO,
        stage_gap: Duration::ZERO,
        sync_timeout: Duration::from_secs(1),
        reaction: Duration::from_millis(40),
    };
}

impl Default for Pace {
    fn default() -> Self {
        Pace::CAREFUL
    }
}

#[derive(Clone, Debug)]
pub struct Request<'a> {
    pub show: &'a Show,
    pub options: Options,
    pub selection: Selection,
    pub pace: Pace,
    /// Name and firmware stored in the safety backup.
    pub device: String,
    pub firmware: Option<String>,
}

impl<'a> Request<'a> {
    pub fn new(show: &'a Show) -> Request<'a> {
        Request {
            show,
            options: Options::default(),
            selection: Selection::all(),
            pace: Pace::default(),
            device: "RØDECaster".into(),
            firmware: None,
        }
    }

    /// The request that undoes a restore: the safety backup, limited to what the restore touched
    /// and with every kind of change allowed, since it returns to a state the console was in.
    /// `custom_levels` says whether the restore was allowed to write levels of custom mixes.
    pub fn undo(backup: &'a Show, touched: &[ItemRef], custom_levels: bool) -> Request<'a> {
        Request {
            options: Options::undo(custom_levels),
            selection: Selection::touched(touched),
            ..Request::new(backup)
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Progress {
    /// A fresh state is requested before anything is planned.
    Syncing,
    SavingBackup,
    Started {
        stages: Vec<Stage>,
        writes: usize,
    },
    StageStarted {
        stage: Stage,
        writes: usize,
    },
    Written {
        done: usize,
        total: usize,
    },
    Paused,
    Resumed,
    Verifying {
        stage: Stage,
    },
    Verified {
        stage: Stage,
        differing: usize,
    },
}

/// Why a restore stopped before the end.
#[derive(Clone, Debug, PartialEq)]
pub enum Interruption {
    /// Nothing was written.
    Refused(String),
    /// Nothing was written.
    BackupFailed(String),
    Cancelled,
    ConnectionLost {
        reason: Reason,
        detail: String,
    },
    /// The console did not send its state after the stage (or before the restore).
    NotVerified(Option<Stage>),
    /// A structure change was not applied, so the following stages were not attempted.
    StructureNotApplied,
    /// The console kept being changed while the stage was written.
    Unsettled(Stage),
    /// The console started something that a restore must not disturb.
    Busy(String),
    /// What the undo would need could not be saved.
    JournalFailed(String),
    /// A planned write is on no list. It was not sent.
    Forbidden(String),
    /// The guard of the session did not let a write through. It was not sent.
    Guarded(Refusal),
}

impl Interruption {
    /// True when the state of the console is no longer known: connect again before anything else.
    pub fn is_loss(&self) -> bool {
        matches!(self, Interruption::ConnectionLost { .. } | Interruption::NotVerified(_))
    }
}

impl fmt::Display for Interruption {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Interruption::Refused(why) => f.write_str(&tr!("The restore did not start: {why}.", why = why)),
            Interruption::BackupFailed(why) => {
                f.write_str(&tr!("The safety backup could not be saved ({why}), so nothing was changed.", why = why))
            }
            Interruption::Cancelled => {
                f.write_str(&tr!("The restore was cancelled. What was already sent stays on the console."))
            }
            Interruption::ConnectionLost { detail, .. } => f.write_str(&tr!("The connection to the console was lost ({detail}). What was sent before that is not checked.", detail = detail)),
            Interruption::NotVerified(Some(stage)) => f.write_str(&tr!("The console did not send its state after the {stage} stage, so the restore stopped there.", stage = super::labels::lowered(&stage.shown()))),
            Interruption::NotVerified(None) => {
                f.write_str(&tr!("The console did not send its state, so the result could not be checked."))
            }
            Interruption::StructureNotApplied => f.write_str(&tr!(
                "The console did not apply the structure changes, so the other stages were not attempted."
            )),
            Interruption::Unsettled(stage) => f.write_str(&tr!("The console kept being changed during the {stage} stage, so the restore stopped there.", stage = super::labels::lowered(&stage.shown()))),
            Interruption::Busy(why) => f.write_str(&tr!("The restore stopped: {why}.", why = why)),
            Interruption::JournalFailed(why) => {
                f.write_str(&tr!("The restore stopped because its undo could not be saved ({why}).", why = why))
            }
            Interruption::Forbidden(what) => {
                f.write_str(&tr!("The restore stopped before writing {what}, which must never be written.", what = what))
            }
            Interruption::Guarded(refusal) => f.write_str(&tr!("The restore stopped before a setting it may not write without your consent: {refusal}. \
                 What was already sent stays on the console.", refusal = refusal)),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StageReport {
    pub stage: Stage,
    /// Messages sent.
    pub written: usize,
    /// What still differs after the stage, according to the console; empty when the stage is proven.
    pub differing: Vec<Step>,
}

/// What a restore did and what it did not. Nothing in it is assumed: when [`Report::checked`] is
/// false the console could not be read again at the end, and the lists are those of the last
/// state it sent.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Report {
    /// The state saved before the first write; none when there was nothing to write.
    pub backup: Option<Show>,
    pub stages: Vec<StageReport>,
    /// Messages sent.
    pub written: usize,
    /// Everything a write was started for, to limit an undo to it.
    pub touched: Vec<ItemRef>,
    pub interruption: Option<Interruption>,
    /// The lists below come from a state the console sent after the last write.
    pub checked: bool,
    /// Differences the restore should have removed.
    pub remaining: Vec<Step>,
    /// Dangerous differences the user did not agree to write.
    pub declined: Vec<Step>,
    pub not_restorable: Vec<NotRestorable>,
    pub faders: Vec<FaderMove>,
    /// A fresh state from the console proved that nothing that could be written is left.
    pub verified: bool,
}

impl Report {
    /// Everything that could be written is on the console.
    pub fn is_complete(&self) -> bool {
        self.interruption.is_none() && self.checked && self.remaining.is_empty()
    }

    /// The console is exactly as in the show, including what a restore cannot write.
    pub fn is_exact(&self) -> bool {
        self.is_complete()
            && self.declined.is_empty()
            && self.not_restorable.is_empty()
            && self.faders.is_empty()
    }

    pub fn selection(&self) -> Selection {
        Selection::touched(&self.touched)
    }
}

/// What the engine needs from the application around it. Closures that save the backup are
/// enough for tests.
pub trait Host {
    /// Saves the state the console is in and what is about to be changed, so that the restore can
    /// be undone even after a crash. An error stops it before anything is written.
    fn begin(&mut self, backup: &mut Show, planned: &[ItemRef]) -> Result<(), String>;

    /// Something that was not planned at first is about to be changed too.
    fn extend(&mut self, _items: &[ItemRef]) -> Result<(), String> {
        Ok(())
    }

    /// Property changes the user asked for meanwhile and that cannot wait, such as a mute. Called
    /// between two steps and during a pause, with the state of that moment.
    fn urgent(&mut self, _tree: &Node) -> Vec<Change> {
        Vec::new()
    }
}

impl<F: FnMut(&mut Show, &[ItemRef]) -> Result<(), String>> Host for F {
    fn begin(&mut self, backup: &mut Show, planned: &[ItemRef]) -> Result<(), String> {
        self(backup, planned)
    }
}

/// Asks the console for its whole state again, on the interface already in use, and replaces
/// the mirror with it. Only the session-open message is sent, never anything that closes or
/// resets the interface.
pub fn resync<T: Transport>(session: &mut Session<T>, timeout: Duration) -> Result<(), SessionError> {
    for report in usb::to_reports(&usb::SESSION_OPEN).chunks(REPORT_SIZE) {
        session.transport_mut().write_report(report)?;
    }
    let deadline = Instant::now() + timeout;
    while let Some(left) = deadline.checked_duration_since(Instant::now()) {
        match session.poll(left.min(Duration::from_millis(100))) {
            Ok(Some(Event::FullSync)) => return Ok(()),
            Ok(_) | Err(SessionError::Decode(_)) => {}
            Err(e) => return Err(e),
        }
    }
    Err(SessionError::Timeout)
}

/// Why the console must be left alone now.
fn busy_reason(tree: &Node) -> Option<String> {
    let value = |node: &str, key: &str| {
        tree.find(node).and_then(|(_, n)| n.prop(key)).and_then(Value::as_i64).unwrap_or(0)
    };
    if recordings::is_recording(tree) {
        return Some(tr!("a recording is in progress; stop it first"));
    }
    if super::console::read(tree).and_then(|s| s.control).is_some_and(|c| c.is_busy()) {
        return Some(tr!("the console is busy with a show import, export or creation"));
    }
    if value("SYSTEM", "transferModeType") != 0 {
        return Some(tr!("the console is in transfer mode; leave it first"));
    }
    None
}

/// Why the restore stops after `e`.
fn stopped(e: SessionError) -> Interruption {
    match e {
        SessionError::Refused(refusal) => Interruption::Guarded(refusal),
        other => lost(&other),
    }
}

fn lost(e: &SessionError) -> Interruption {
    let reason = match e {
        SessionError::Io(e) if is_disconnect(e) => Reason::Unplugged,
        SessionError::Stalled(stall) => (*stall).into(),
        _ => Reason::Io,
    };
    Interruption::ConnectionLost { reason, detail: e.to_string() }
}

/// What became of a write or of a step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Flow {
    Next,
    /// Left aside: no longer safe, or the console did not follow.
    Skipped,
    /// The structure of the console changed: plan the stage again.
    Changed,
}

/// The pads and the pad effects in their order, by identity.
fn board_of(tree: &Node) -> Vec<(Option<i64>, Option<i64>)> {
    ["SOUNDPADS", "PADEFFECTS"]
        .into_iter()
        .filter_map(|list| tree.find(list))
        .flat_map(|(_, list)| &list.children)
        .map(|n| (key_of(n), n.prop("padType").and_then(Value::as_i64)))
        .collect()
}

struct Run<'a, T: Transport> {
    session: &'a mut Session<T>,
    request: &'a Request<'a>,
    controls: &'a Controls,
    host: &'a mut dyn Host,
    progress: &'a mut dyn FnMut(Progress),
    report: Report,
    touched: BTreeSet<ItemRef>,
    journaled: BTreeSet<ItemRef>,
    references: References,
    /// Targets the console did not follow, not tried again, and the outputs they are part of.
    stubborn: BTreeSet<Target>,
    unready: BTreeSet<ItemRef>,
    total: usize,
    last_write: Option<Instant>,
    /// The mirror is a state the console sent after the last write.
    fresh: bool,
    /// [`Session::out_of_step`] when the mirror was last known to be right.
    followed: usize,
    /// Changes of structure the console reported, and how many of them the current plan knows.
    structural: usize,
    planned: usize,
    /// The next change of structure is the console's answer to the last write.
    answering: bool,
}

/// Restores `request.show` on the console behind `session`.
///
/// The state is requested afresh and a plan is made from it. When there is something to write, a
/// safety backup is handed to `host` (nothing is written if that fails), then each stage is sent
/// at the pace of the request and checked. `progress` is told what happens; `controls` pauses or
/// cancels between two steps.
pub fn run<T: Transport>(
    session: &mut Session<T>,
    request: &Request,
    controls: &Controls,
    host: &mut dyn Host,
    progress: &mut dyn FnMut(Progress),
) -> Report {
    let mut run = Run {
        session,
        request,
        controls,
        host,
        progress,
        report: Report::default(),
        touched: BTreeSet::new(),
        journaled: BTreeSet::new(),
        references: References::default(),
        stubborn: BTreeSet::new(),
        unready: BTreeSet::new(),
        total: 0,
        last_write: None,
        fresh: false,
        followed: 0,
        structural: 0,
        planned: 0,
        answering: false,
    };
    if let Err(interruption) = run.start() {
        run.report.interruption = Some(interruption);
    }
    run.conclude()
}

impl<T: Transport> Run<'_, T> {
    fn tree(&self) -> Result<&Node, Interruption> {
        self.session.tree().ok_or(Interruption::NotVerified(None))
    }

    fn plan(&self) -> Result<Plan, Interruption> {
        let r = self.request;
        Ok(plan_from(self.tree()?, r.show, r.firmware.as_deref(), &r.options, &r.selection, &self.references))
    }

    /// The steps of a stage that may still be sent: not those the console did not follow, nor
    /// the removal of a pad made since the backup, which no undo could bring back.
    fn pending(&self, stage: Stage) -> Result<Vec<Step>, Interruption> {
        let saved = |index: i32, kind: PadType| {
            self.report
                .backup
                .as_ref()
                .and_then(|b| pads::find_pad(&b.tree, index))
                .is_some_and(|p| p.kind == kind)
        };
        let possible = |w: &Write| match w {
            Write::RemovePad { index, kind } => saved(*index, *kind),
            other => other.target().is_none_or(|t| !self.stubborn.contains(t)),
        };
        Ok(self.plan()?.in_stage(stage).filter(|s| s.writes.iter().all(possible)).cloned().collect())
    }

    /// Reads the whole state of the console again.
    fn sync(&mut self, stage: Option<Stage>) -> Result<(), Interruption> {
        resync(self.session, self.request.pace.sync_timeout).map_err(|e| match e {
            SessionError::Timeout => Interruption::NotVerified(stage),
            other => lost(&other),
        })?;
        self.followed = self.session.out_of_step();
        self.fresh = true;
        Ok(())
    }

    /// Processes what the console sent, waiting up to `timeout` for the first message, and counts
    /// the changes of structure, including those the mirror could not follow.
    fn listen(&mut self, timeout: Duration) -> Result<(), Interruption> {
        let events = self.session.drain(timeout).map_err(|e| lost(&e))?;
        let missed = self.session.out_of_step() - self.followed;
        let structural = events.iter().filter(|e| e.is_structural()).count() + missed;
        if structural > 0 {
            self.structural += structural;
            self.followed += missed;
            self.fresh = false;
            let answer = std::mem::take(&mut self.answering) && structural == 1;
            if !answer && self.last_write.is_some_and(|t| t.elapsed() < CROSSING) {
                self.touch_board()?;
            }
        }
        Ok(())
    }

    /// Whether the structure changed since the current plan was made.
    fn outdated(&self) -> bool {
        self.structural != self.planned
    }

    /// A write may have crossed a change of the board and reached the neighbour of its pad: every
    /// pad becomes part of what an undo puts back.
    fn touch_board(&mut self) -> Result<(), Interruption> {
        let pads: Vec<ItemRef> = pads::pads(self.tree()?).iter().map(|p| ItemRef::Pad(p.index)).collect();
        self.touch(&pads)
    }

    fn touch(&mut self, items: &[ItemRef]) -> Result<(), Interruption> {
        let new: Vec<ItemRef> = items.iter().filter(|i| !self.journaled.contains(i)).cloned().collect();
        if !new.is_empty() {
            self.host.extend(&new).map_err(Interruption::JournalFailed)?;
            self.journaled.extend(new);
        }
        self.touched.extend(items.iter().cloned());
        Ok(())
    }

    /// Waits while processing what the console sends.
    fn rest(&mut self, time: Duration) -> Result<(), Interruption> {
        let deadline = Instant::now() + time;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            self.listen(left.min(POLL))?;
            if left <= POLL {
                return Ok(());
            }
        }
    }

    /// Waits until `done` holds on the state of the console; false when the reaction time is over.
    fn expect(&mut self, done: impl Fn(&Node) -> bool) -> Result<bool, Interruption> {
        let deadline = Instant::now() + self.request.pace.reaction;
        loop {
            if done(self.tree()?) {
                return Ok(true);
            }
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Ok(false);
            }
            self.listen(left.min(POLL))?;
        }
    }

    /// Sends what the user asked for meanwhile, then honours pause and cancel.
    fn gate(&mut self) -> Result<(), Interruption> {
        self.urgent()?;
        if self.controls.is_paused() && !self.controls.is_cancelled() {
            (self.progress)(Progress::Paused);
            while self.controls.is_paused() && !self.controls.is_cancelled() {
                self.listen(PAUSE_POLL)?;
                self.urgent()?;
            }
            (self.progress)(Progress::Resumed);
        }
        if self.controls.is_cancelled() { Err(Interruption::Cancelled) } else { Ok(()) }
    }

    fn urgent(&mut self) -> Result<(), Interruption> {
        self.listen(Duration::ZERO)?;
        let Some(tree) = self.session.tree() else { return Ok(()) };
        for change in self.host.urgent(tree) {
            if matches!(change, Change::PropertyChanged { .. }) {
                match self.session.send_change(change) {
                    Ok(()) => self.fresh = false,
                    Err(SessionError::Refused(_)) => {}
                    Err(e) => return Err(lost(&e)),
                }
            }
        }
        Ok(())
    }

    fn start(&mut self) -> Result<(), Interruption> {
        (self.progress)(Progress::Syncing);
        self.sync(None)?;
        let tree = self.tree()?;
        if let Some(reason) = busy_reason(tree) {
            return Err(Interruption::Refused(reason));
        }
        let mut backup = Show::from_tree(
            tree,
            &self.request.device,
            self.request.firmware.as_deref(),
            ExportOptions::default(),
        );
        let plan = self.plan()?;
        self.keep_lists(&plan);
        if plan.is_empty() {
            return Ok(());
        }
        backup.notes = format!("Saved automatically before restoring \"{}\".", self.request.show.name);
        backup.tags = vec!["safety-backup".into()];
        (self.progress)(Progress::SavingBackup);
        let planned = plan.items();
        self.host.begin(&mut backup, &planned).map_err(Interruption::BackupFailed)?;
        self.journaled = planned.into_iter().collect();
        self.report.backup = Some(backup);
        self.total = plan.messages();
        (self.progress)(Progress::Started { stages: plan.stages(), writes: self.total });
        self.stages()
    }

    fn stages(&mut self) -> Result<(), Interruption> {
        let mut restarts = 0;
        let mut n = 0;
        while let Some(stage) = Stage::ALL.get(n).copied() {
            if self.last_write.is_some() {
                self.rest(self.request.pace.stage_gap)?;
                if self.outdated() {
                    self.sync(Some(stage))?;
                }
            }
            if let Some(reason) = busy_reason(self.tree()?) {
                return Err(Interruption::Busy(reason));
            }
            if stage != Stage::Structure && !self.pending(Stage::Structure)?.is_empty() {
                restarts += 1;
                if restarts > MAX_RESTARTS {
                    return Err(Interruption::Unsettled(stage));
                }
                n = 0;
                continue;
            }
            self.stage(stage)?;
            n += 1;
        }
        Ok(())
    }

    fn stage(&mut self, stage: Stage) -> Result<(), Interruption> {
        let before = self.report.written;
        let mut replans = 0;
        let mut tried: BTreeSet<String> = BTreeSet::new();
        loop {
            self.planned = self.structural;
            let steps = self.pending(stage)?;
            if steps.is_empty() {
                break;
            }
            if replans == 0 {
                let writes = steps.iter().flat_map(|s| &s.writes).map(Write::messages).sum();
                (self.progress)(Progress::StageStarted { stage, writes });
            }
            tried.extend(steps.iter().map(|s| s.description.clone()));
            if self.steps(&steps)? != Flow::Changed {
                break;
            }
            replans += 1;
            if replans > MAX_REPLANS {
                return Err(Interruption::Unsettled(stage));
            }
            self.sync(Some(stage))?;
        }
        let written = self.report.written - before;
        if written == 0 {
            return Ok(());
        }
        (self.progress)(Progress::Verifying { stage });
        self.sync(Some(stage))?;
        let differing = self.pending(stage)?;
        (self.progress)(Progress::Verified { stage, differing: differing.len() });
        let failed = stage == Stage::Structure
            && !differing.is_empty()
            && differing.iter().all(|s| tried.contains(&s.description));
        match self.report.stages.iter_mut().find(|s| s.stage == stage) {
            Some(report) => {
                report.written += written;
                report.differing = differing;
            }
            None => self.report.stages.push(StageReport { stage, written, differing }),
        }
        if failed { Err(Interruption::StructureNotApplied) } else { Ok(()) }
    }

    fn steps(&mut self, steps: &[Step]) -> Result<Flow, Interruption> {
        for step in steps {
            for write in &step.writes {
                self.gate()?;
                self.listen(Duration::ZERO)?;
                if self.outdated() {
                    return Ok(Flow::Changed);
                }
                match self.write(step, write)? {
                    Flow::Next if self.outdated() => return Ok(Flow::Changed),
                    Flow::Next => {}
                    Flow::Skipped => break,
                    Flow::Changed => return Ok(Flow::Changed),
                }
            }
        }
        Ok(Flow::Next)
    }

    /// Whether the step is still as safe as when it was planned: the value it starts from may
    /// have been changed on the console since.
    fn still_agreed(&self, write: &Write) -> Result<bool, Interruption> {
        let Write::Set { target, property, value } = write else { return Ok(true) };
        let tree = self.tree()?;
        let Some(node) = target.node(tree) else { return Ok(true) };
        let Some(current) = node.prop(property) else { return Ok(true) };
        let before = self.references.before(node, property, current);
        let risks = classify::risks(tree, node, property, before, value);
        Ok(risks.iter().all(|d| self.request.options.allows(*d)))
    }

    /// An output is not switched to its custom mix when one of its levels could not be set.
    fn opens_unready_mix(&self, step: &Step, write: &Write) -> bool {
        matches!(write, Write::Set { property, .. } if property == "outputMixMinus")
            && step.items.iter().any(|i| self.unready.contains(i))
    }

    fn write(&mut self, step: &Step, write: &Write) -> Result<Flow, Interruption> {
        if !self.still_agreed(write)? || self.opens_unready_mix(step, write) {
            return Ok(Flow::Skipped);
        }
        self.touch(&step.items)?;
        let tree = self.tree()?;
        let changes = match write.compile(tree) {
            Ok(changes) => changes,
            Err(Blocked::Gone) => return Ok(Flow::Changed),
            Err(Blocked::Forbidden(what)) => return Err(Interruption::Forbidden(what)),
        };
        match write {
            Write::AddPad(pad) => self.add_pad(pad, changes),
            Write::RemovePad { index, .. } => {
                let had_effects = pads::effects_parameters(tree, *index).is_some();
                self.send_all(changes)?;
                if had_effects { self.effects_removed(*index) } else { self.pause_after() }
            }
            Write::Unlink(cell) | Write::Relink(cell) => {
                let wanted = matches!(write, Write::Relink(_));
                self.send_all(changes)?;
                if !self.expect(|t| cell.node(t).is_none_or(|n| is_linked(n) == wanted))? {
                    self.stubborn.insert(cell.clone());
                    self.unready
                        .extend(step.items.iter().filter(|i| matches!(i, ItemRef::Output(_))).cloned());
                    return Ok(Flow::Skipped);
                }
                Ok(Flow::Next)
            }
            Write::Set { target, property, .. } => {
                if property == "inputMicrophoneType"
                    && let Some(input) = target.node(tree).cloned()
                {
                    self.references.record(&input);
                }
                self.send_all(changes)?;
                self.pause_after()
            }
            Write::CellLevel { .. } => {
                self.send_all(changes)?;
                self.pause_after()
            }
        }
    }

    fn send_all(&mut self, changes: Vec<Change>) -> Result<(), Interruption> {
        changes.into_iter().try_for_each(|c| self.send(c))
    }

    /// The permit for a write the guard holds back, when the user agreed to what it can do.
    fn permit(&self, change: &Change) -> Option<Permit> {
        let Change::PropertyChanged { name, .. } = change else { return None };
        let (danger, guarded) = classify::guarded(name)?;
        self.request.options.allows(danger).then(|| Permit::grant(guarded))
    }

    fn send(&mut self, change: Change) -> Result<(), Interruption> {
        let _permit = self.permit(&change);
        self.session.send_change(change).map_err(stopped)?;
        self.fresh = false;
        self.last_write = Some(Instant::now());
        self.report.written += 1;
        let done = self.report.written;
        self.total = self.total.max(done);
        (self.progress)(Progress::Written { done, total: self.total });
        Ok(())
    }

    fn pause_after(&mut self) -> Result<Flow, Interruption> {
        self.rest(self.request.pace.write_gap)?;
        Ok(Flow::Next)
    }

    /// The console removes the effects of an effect pad by itself, which shifts the ones after
    /// them. Nothing else is written until it has, or until its state says that it does not.
    fn effects_removed(&mut self, pad_index: i32) -> Result<Flow, Interruption> {
        let before = self.structural;
        self.answering = true;
        let gone = self.expect(move |t| pads::effects_parameters(t, pad_index).is_none())?;
        self.answering = false;
        if gone {
            if self.structural == before + 1 {
                self.planned += 1;
            }
            return Ok(Flow::Next);
        }
        let board = board_of(self.tree()?);
        self.sync(Some(Stage::Structure))?;
        Ok(if board_of(self.tree()?) == board { Flow::Next } else { Flow::Changed })
    }

    /// Creates a pad: an empty node, then its properties. It is never left half made by a pause or
    /// a cancel. When the board changes meanwhile, the state is read again and the rest goes to the
    /// same pad, wherever it is.
    fn add_pad(&mut self, pad: &NewPad, changes: Vec<Change>) -> Result<Flow, Interruption> {
        let mut seen = self.structural;
        for change in changes {
            self.listen(Duration::ZERO)?;
            if self.structural != seen {
                seen = self.structural;
                self.sync(Some(Stage::Structure))?;
            }
            let Some(change) = place(self.tree()?, pad.index, change) else { return Ok(Flow::Changed) };
            self.send(change)?;
            self.rest(self.request.pace.write_gap)?;
        }
        Ok(Flow::Next)
    }

    fn keep_lists(&mut self, plan: &Plan) {
        self.report.remaining = plan.steps.clone();
        self.report.declined = plan.dangerous.clone();
        self.report.not_restorable = plan.not_restorable.clone();
        self.report.faders = plan.faders.clone();
    }

    fn conclude(mut self) -> Report {
        let readable = !self.report.interruption.as_ref().is_some_and(Interruption::is_loss);
        if readable && !self.fresh {
            let read = self.rest(self.request.pace.stage_gap).and_then(|_| self.sync(None));
            if let Err(why) = read {
                self.report.interruption.get_or_insert(why);
            }
        }
        if readable
            && self.fresh
            && let Ok(plan) = self.plan()
        {
            self.keep_lists(&plan);
            self.report.checked = true;
        }
        self.report.touched = std::mem::take(&mut self.touched).into_iter().collect();
        self.report.verified = self.report.is_complete();
        self.report
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bl2_a_refusal_by_the_guard_is_not_a_lost_connection() {
        let refusal = Refusal::UnknownEffect { property: "x".into() };
        let why = stopped(SessionError::Refused(refusal.clone()));
        assert_eq!(why, Interruption::Guarded(refusal));
        assert!(!why.is_loss() && why.to_string().contains("x is unknown"), "{why}");
        assert!(stopped(SessionError::Io(std::io::Error::other("gone"))).is_loss());
    }
}
