//! Sends a restore to the console, stage by stage, and proves what was applied.
//!
//! The console does not echo the writes it receives, so the local mirror always agrees with what
//! was sent. To check, a new session handshake is sent on the interface that is already open
//! and the console answers with its whole state ([`resync`]); the interface is never closed.
//! The state received is compared with the show, stage by stage; later stages are planned from
//! the fresh state, never from what was assumed.

use std::collections::BTreeSet;
use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use opencaster_protocol::usb::{self, REPORT_SIZE};
use opencaster_protocol::{Change, Node, Value};

use super::classify::is_forbidden;
use super::{ItemRef, Options, Selection, Stage, Step, plan_with};
use crate::session::{Event, Session, SessionError};
use crate::snapshot::{ExportOptions, Show};
use crate::transport::Transport;

const POLL: Duration = Duration::from_millis(20);
const PAUSE_POLL: Duration = Duration::from_millis(50);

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
}

impl Pace {
    /// What a real console gets: one write every 15 ms.
    pub const CAREFUL: Pace = Pace {
        write_gap: Duration::from_millis(15),
        stage_gap: Duration::from_millis(400),
        sync_timeout: Duration::from_secs(5),
    };

    /// No waiting, for the simulated console.
    pub const INSTANT: Pace =
        Pace { write_gap: Duration::ZERO, stage_gap: Duration::ZERO, sync_timeout: Duration::from_secs(1) };
}

impl Default for Pace {
    fn default() -> Self {
        Pace::CAREFUL
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verify {
    /// A fresh full state after each stage, compared with the show.
    EachStage,
    /// Send everything without asking the console for its state. The result is not proven.
    Never,
}

#[derive(Clone, Debug)]
pub struct Request<'a> {
    pub show: &'a Show,
    pub options: Options,
    pub selection: Selection,
    pub pace: Pace,
    pub verify: Verify,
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
            verify: Verify::EachStage,
            device: "RØDECaster".into(),
            firmware: None,
        }
    }

    /// The request that undoes a restore: the safety backup, limited to what the restore touched
    /// and with every kind of change allowed, since it returns to a state the console was in.
    pub fn undo(backup: &'a Show, touched: &[ItemRef]) -> Request<'a> {
        Request {
            options: Options::everything(),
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
    ConnectionLost(String),
    /// The console did not send its state after the stage (or before the restore).
    NotVerified(Option<Stage>),
    /// A structure change was not applied, so the following stages were not attempted.
    StructureNotApplied,
}

impl fmt::Display for Interruption {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Interruption::Refused(why) => write!(f, "The restore did not start: {why}."),
            Interruption::BackupFailed(why) => {
                write!(f, "The safety backup could not be saved ({why}), so nothing was changed.")
            }
            Interruption::Cancelled => f.write_str(
                "The restore was cancelled. What was already sent stays on the console; undo it from the safety backup.",
            ),
            Interruption::ConnectionLost(why) => write!(
                f,
                "The connection to the console was lost ({why}). Reconnect, then undo or run the restore again."
            ),
            Interruption::NotVerified(Some(stage)) => write!(
                f,
                "The console did not send its state after the {} stage, so the restore stopped there.",
                stage.label().to_lowercase()
            ),
            Interruption::NotVerified(None) => {
                f.write_str("The console did not send its state, so the result could not be checked.")
            }
            Interruption::StructureNotApplied => f.write_str(
                "The console did not apply the structure changes, so the other stages were not attempted.",
            ),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StageReport {
    pub stage: Stage,
    pub written: usize,
    /// What still differs after the stage, according to the console; empty when the stage is proven.
    pub differing: Vec<Step>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Report {
    /// The state saved before the first write.
    pub backup: Option<Show>,
    pub stages: Vec<StageReport>,
    pub written: usize,
    /// Everything a write was started for, to limit an undo to it.
    pub touched: Vec<ItemRef>,
    pub interruption: Option<Interruption>,
    /// Differences left when the restore ended, from the last state of the console.
    pub remaining: Vec<Step>,
    /// True when a fresh state from the console proved that nothing is left to restore.
    pub verified: bool,
}

impl Report {
    pub fn is_complete(&self) -> bool {
        self.interruption.is_none() && self.remaining.is_empty()
    }

    pub fn selection(&self) -> Selection {
        Selection::touched(&self.touched)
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

fn busy_reason(tree: &Node) -> Option<&'static str> {
    let flag = |node: &str, key: &str| {
        tree.find(node).and_then(|(_, n)| n.prop(key)).and_then(Value::as_i64).unwrap_or(0) != 0
    };
    if flag("RECORDER", "recordState") {
        return Some("a recording is in progress; stop it first");
    }
    if super::console::read(tree).and_then(|s| s.control).is_some_and(|c| c.is_busy()) {
        return Some("the console is busy with a show import, export or creation");
    }
    if flag("SYSTEM", "transferModeType") {
        return Some("the console is in transfer mode; leave it first");
    }
    None
}

fn wait<T: Transport>(session: &mut Session<T>, gap: Duration) -> Result<(), SessionError> {
    let deadline = Instant::now() + gap;
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        session.drain(left.min(POLL))?;
        if left <= POLL {
            return Ok(());
        }
    }
}

fn lost(e: &SessionError) -> Interruption {
    Interruption::ConnectionLost(e.to_string())
}

/// Restores `request.show` on the console behind `session`.
///
/// The state is requested afresh, a safety backup of it is handed to `save_backup` (nothing is
/// written if that fails), then each stage is sent at the pace of the request and checked.
/// `progress` is told what happens; `controls` pauses or cancels between two writes.
pub fn run<T: Transport>(
    session: &mut Session<T>,
    request: &Request,
    controls: &Controls,
    save_backup: &mut dyn FnMut(&mut Show) -> Result<(), String>,
    progress: &mut dyn FnMut(Progress),
) -> Report {
    let mut report = Report::default();
    let verify = request.verify == Verify::EachStage;
    let firmware = request.firmware.as_deref();

    progress(Progress::Syncing);
    if verify && let Err(e) = resync(session, request.pace.sync_timeout) {
        report.interruption = Some(match e {
            SessionError::Timeout => Interruption::NotVerified(None),
            other => lost(&other),
        });
        return report;
    }
    let Some(tree) = session.tree() else {
        report.interruption = Some(Interruption::Refused("the console state is not available yet".into()));
        return report;
    };
    if let Some(reason) = busy_reason(tree) {
        report.interruption = Some(Interruption::Refused(reason.into()));
        return report;
    }
    let mut backup = Show::from_tree(tree, &request.device, firmware, ExportOptions::default());
    backup.notes = format!("Saved automatically before restoring \"{}\".", request.show.name);
    backup.tags = vec!["safety-backup".into()];
    progress(Progress::SavingBackup);
    if let Err(why) = save_backup(&mut backup) {
        report.interruption = Some(Interruption::BackupFailed(why));
        return report;
    }
    report.backup = Some(backup);

    let first = plan_with(tree, request.show, firmware, &request.options, &request.selection);
    let stages = first.stages();
    let total = first.changes().len();
    if stages.is_empty() {
        report.verified = verify;
        return report;
    }
    progress(Progress::Started { stages: stages.clone(), writes: total });

    let mut touched: BTreeSet<ItemRef> = BTreeSet::new();
    let mut done = 0usize;
    let mut plan = first;
    'stages: for (n, stage) in stages.iter().copied().enumerate() {
        if n > 0 {
            if let Err(e) = wait(session, request.pace.stage_gap) {
                report.interruption = Some(lost(&e));
                break;
            }
            let Some(tree) = session.tree() else { break };
            plan = plan_with(tree, request.show, firmware, &request.options, &request.selection);
            if plan.in_stage(Stage::Structure).next().is_some() {
                report.interruption = Some(Interruption::StructureNotApplied);
                break;
            }
        }
        let steps: Vec<Step> = plan.in_stage(stage).cloned().collect();
        let writes: usize = steps.iter().map(|s| s.changes.len()).sum();
        progress(Progress::StageStarted { stage, writes });
        let mut stage_written = 0usize;
        for step in &steps {
            for change in &step.changes {
                if controls.is_paused() {
                    progress(Progress::Paused);
                    while controls.is_paused() && !controls.is_cancelled() {
                        if let Err(e) = session.drain(PAUSE_POLL) {
                            report.interruption = Some(lost(&e));
                            break 'stages;
                        }
                    }
                    progress(Progress::Resumed);
                }
                if controls.is_cancelled() {
                    report.interruption = Some(Interruption::Cancelled);
                    break 'stages;
                }
                if let Change::PropertyChanged { name, .. } = change
                    && is_forbidden(name)
                {
                    report.interruption =
                        Some(Interruption::Refused(format!("{name} must never be written by a restore")));
                    break 'stages;
                }
                touched.extend(step.items.iter().cloned());
                if let Err(e) = session.send_change(change.clone()) {
                    report.interruption = Some(lost(&e));
                    break 'stages;
                }
                done += 1;
                stage_written += 1;
                progress(Progress::Written { done, total: total.max(done) });
                if let Err(e) = wait(session, request.pace.write_gap) {
                    report.interruption = Some(lost(&e));
                    break 'stages;
                }
            }
        }
        let mut differing = Vec::new();
        if verify {
            progress(Progress::Verifying { stage });
            match resync(session, request.pace.sync_timeout) {
                Ok(()) => {}
                Err(SessionError::Timeout) => {
                    report.stages.push(StageReport { stage, written: stage_written, differing });
                    report.interruption = Some(Interruption::NotVerified(Some(stage)));
                    break;
                }
                Err(e) => {
                    report.interruption = Some(lost(&e));
                    break;
                }
            }
            if let Some(tree) = session.tree() {
                differing = plan_with(tree, request.show, firmware, &request.options, &request.selection)
                    .in_stage(stage)
                    .cloned()
                    .collect();
            }
            progress(Progress::Verified { stage, differing: differing.len() });
        }
        report.stages.push(StageReport { stage, written: stage_written, differing });
    }
    report.written = done;
    report.touched = touched.into_iter().collect();

    let lost_connection = matches!(report.interruption, Some(Interruption::ConnectionLost(_)));
    let unanswered = matches!(report.interruption, Some(Interruption::NotVerified(_)));
    if verify && !lost_connection && !unanswered {
        match resync(session, request.pace.sync_timeout) {
            Ok(()) => report.verified = report.interruption.is_none(),
            Err(SessionError::Timeout) => {
                report.interruption.get_or_insert(Interruption::NotVerified(None));
            }
            Err(e) => {
                report.interruption.get_or_insert(lost(&e));
            }
        }
    }
    if let Some(tree) = session.tree() {
        report.remaining =
            plan_with(tree, request.show, firmware, &request.options, &request.selection).steps;
    }
    report.verified = report.verified && report.remaining.is_empty();
    report
}
