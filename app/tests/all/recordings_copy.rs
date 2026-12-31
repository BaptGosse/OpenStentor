use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use jiff::tz::TimeZone;
use openstentor_app::copies::{self, ID_BASE, Origin, RowState, Session, Status};
use openstentor_app::local;
use openstentor_app::transfers::{BatchReport, BatchStatus, BatchUpdate};
use openstentor_app::worker::{Command, Source, Update, Worker};
use openstentor_device::recordings;
use openstentor_device::transfer;
use openstentor_protocol::Node;

struct Demo {
    worker: Worker,
    updates: Receiver<Update>,
    _shows: tempfile::TempDir,
    cache: tempfile::TempDir,
    tree: Node,
}

impl Demo {
    fn start() -> Demo {
        let shows = tempfile::tempdir().expect("temp dir");
        let cache = tempfile::tempdir().expect("temp dir");
        let (tx, updates) = mpsc::channel();
        let tx = Mutex::new(tx);
        let worker = Worker::spawn_with(
            Source::Demo,
            shows.path().to_path_buf(),
            cache.path().to_path_buf(),
            move |u| {
                if let Ok(t) = tx.lock() {
                    let _ = t.send(u);
                }
            },
        );
        let mut demo = Demo { worker, updates, _shows: shows, cache, tree: Node::new("") };
        demo.tree = demo.next_tree(|_| true);
        demo
    }

    fn next_tree(&self, until: impl Fn(&Node) -> bool) -> Node {
        let deadline = Instant::now() + Duration::from_secs(10);
        while Instant::now() < deadline {
            if let Ok(Update::State(state)) = self.updates.recv_timeout(Duration::from_secs(10))
                && let Some(tree) = state.tree
                && until(&tree)
            {
                return (*tree).clone();
            }
        }
        panic!("the console state never matched");
    }

    fn copy(&self, session: &mut Session, request: openstentor_app::transfers::BatchRequest) -> BatchReport {
        self.worker.sender().send(Command::Batch(request)).expect("send");
        let deadline = Instant::now() + Duration::from_secs(30);
        while Instant::now() < deadline {
            if let Ok(Update::Batch(update)) = self.updates.recv_timeout(Duration::from_secs(10)) {
                session.update(&update, Instant::now());
                if let BatchUpdate::Finished(report) = update {
                    return report;
                }
            }
        }
        panic!("the copy never ended");
    }

    fn card(&self) -> PathBuf {
        self.cache.path().join("demo-card")
    }
}

fn files_of(root: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut out = Vec::new();
    let mut dirs = vec![root.to_path_buf()];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir).expect("list").map(|e| e.expect("entry")) {
            let path = entry.path();
            if path.is_dir() {
                dirs.push(path);
            } else {
                out.push((path.clone(), std::fs::read(&path).expect("read")));
            }
        }
    }
    out.sort();
    out
}

#[test]
fn recordings_are_copied_checked_and_recognised_next_time() {
    let demo = Demo::start();
    let card = demo.card();
    let before = files_of(&card);
    assert!(
        before.iter().any(|(p, _)| p.ends_with("Multitrack/Mic 1.wav")),
        "the demo card has multitrack folders"
    );

    let target = tempfile::tempdir().expect("temp dir");
    let list = recordings::recordings(&demo.tree);
    let plans = copies::plan(&list[..2], target.path(), &TimeZone::UTC);
    assert!(plans.iter().all(|p| p.status == Status::New));
    assert!(plans[0].target_name.starts_with("2026-10-27"), "{}", plans[0].target_name);

    let mut session = Session::new(ID_BASE + 1, plans.clone());
    let report = demo.copy(&mut session, copies::request(ID_BASE + 1, &plans));
    assert_eq!(report.status, BatchStatus::Done, "{report:?}");
    assert!(session.rows.iter().all(|r| r.state == RowState::Done));
    assert!(session.write_notes(&report).is_empty());

    let first = target.path().join(&plans[0].target_name);
    let second = target.path().join(&plans[1].target_name);
    assert_eq!(
        std::fs::read(first.join("Stereo Mix.wav")).expect("copy"),
        std::fs::read(card.join("RODECaster/1 - 27 Oct 2026/Stereo Mix.wav")).expect("source")
    );
    assert!(
        second.join("Multitrack/Mic 2.wav").is_file(),
        "the folder of a multitrack recording comes whole"
    );
    assert_eq!(files_of(&card), before, "nothing on the card changed");
    let tree = demo.next_tree(|t| transfer::transfer_mode(t) == Some(0));
    assert_eq!(transfer::transfer_mode(&tree), Some(0), "the card was given back");

    let again = copies::plan(&list[..2], target.path(), &TimeZone::UTC);
    assert!(again.iter().all(|p| p.status == Status::Copied), "{again:?}");
    assert!(copies::trees(&copies::request(ID_BASE + 2, &again)).is_empty());

    let found = local::scan(target.path(), None);
    assert_eq!(found.len(), 2);
    assert!(found.iter().all(|r| r.origin == Origin::Console));
    demo.worker.stop();
}

#[test]
fn a_cancelled_copy_keeps_what_was_copied_and_a_new_one_finishes_the_job() {
    let demo = Demo::start();
    let target = tempfile::tempdir().expect("temp dir");
    let list = recordings::recordings(&demo.tree);
    let plans = copies::plan(&list, target.path(), &TimeZone::UTC);
    let mut session = Session::new(ID_BASE + 1, plans.clone());
    demo.worker.sender().send(Command::Batch(copies::request(ID_BASE + 1, &plans))).expect("send");
    demo.worker.sender().send(Command::CancelTransfer).expect("cancel");
    let deadline = Instant::now() + Duration::from_secs(30);
    let mut report = None;
    while report.is_none() && Instant::now() < deadline {
        if let Ok(Update::Batch(update)) = demo.updates.recv_timeout(Duration::from_secs(10)) {
            session.update(&update, Instant::now());
            if let BatchUpdate::Finished(r) = update {
                report = Some(r);
            }
        }
    }
    let report = report.expect("the copy ends");
    assert!(session.write_notes(&report).is_empty());
    let resumed = copies::plan(&list, target.path(), &TimeZone::UTC);
    let mut next = Session::new(ID_BASE + 2, resumed.clone());
    let done = demo.copy(&mut next, copies::request(ID_BASE + 2, &resumed));
    assert_eq!(done.status, BatchStatus::Done, "{done:?}");
    assert_eq!(local::scan(target.path(), None).len(), 3);
    demo.worker.stop();
}
