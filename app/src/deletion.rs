//! A series of recordings deleted from the console, one request at a time.
//!
//! Each step is a guarded edit that runs with the live state of the console: it asks the queue of
//! the series what to do next. The page and the automation interface keep sending steps until the
//! series ends, so a recording is asked for only once the previous one has left the list.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use openstentor_device::guard::Danger;
use openstentor_device::recordings::{DeleteQueue, DeleteStep};

use crate::pages::{GuardedEdit, GuardedEditFn};

/// How a series ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ended {
    /// This many recordings left the list.
    Done(usize),
    /// This recording stayed in the list: the rest was not asked for.
    Failed(i64),
}

#[derive(Debug)]
struct Inner {
    queue: DeleteQueue,
    ended: Option<Ended>,
}

/// The series, shared between the thread that watches it and the one that writes.
#[derive(Clone, Debug)]
pub struct Series(Arc<Mutex<Inner>>);

impl Series {
    pub fn new(uids: impl IntoIterator<Item = i64>) -> Series {
        Series(Arc::new(Mutex::new(Inner { queue: DeleteQueue::new(uids), ended: None })))
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// How the series ended, once it did; read once.
    pub fn take_ended(&self) -> Option<Ended> {
        self.lock().ended.take()
    }

    /// Recordings not deleted yet, the one being deleted included.
    pub fn left(&self) -> usize {
        let inner = self.lock();
        inner.queue.waiting() + usize::from(inner.queue.current().is_some())
    }

    /// The next step: asks the queue with the live state of the console. The permit for deleting a
    /// recording is held only for the writes of the step.
    pub fn step(&self) -> GuardedEdit {
        let series = self.clone();
        let make: GuardedEditFn = Box::new(move |tree| {
            let mut inner = series.lock();
            match inner.queue.next(tree, Instant::now()) {
                DeleteStep::Send(writes) => (writes, vec![Danger::DeleteRecording]),
                DeleteStep::Wait => (Vec::new(), Vec::new()),
                DeleteStep::Done(n) => {
                    inner.ended = Some(Ended::Done(n));
                    (Vec::new(), Vec::new())
                }
                DeleteStep::Failed(uid) => {
                    inner.ended = Some(Ended::Failed(uid));
                    (Vec::new(), Vec::new())
                }
            }
        });
        GuardedEdit { make, gesture: None }
    }
}

#[cfg(test)]
mod tests {
    use openstentor_protocol::{Node, Value};

    use super::*;

    fn console(uids: &[i64]) -> Node {
        let mut root = Node::new("Rodecaster");
        let mut list = Node::new("RECORDINGS");
        for uid in uids {
            let mut one = Node::new("RECORDING");
            one.set("recordingUID", Value::Int(*uid as i32));
            one.set("recordingContent", Value::String(format!("Recording {uid}|u{uid}|/f/{uid}.wav||1|2.0")));
            list.children.push(one);
        }
        root.children.push(list);
        root
    }

    fn run(series: &Series, tree: &Node) -> (usize, Vec<Danger>) {
        let edit = series.step();
        let (changes, dangers) = (edit.make)(tree);
        (changes.len(), dangers)
    }

    #[test]
    fn a_step_asks_once_and_holds_the_permit_only_for_a_request() {
        let series = Series::new([1, 2]);
        let mut tree = console(&[1, 2]);
        assert_eq!(series.left(), 2);
        assert_eq!(run(&series, &tree), (1, vec![Danger::DeleteRecording]));
        assert_eq!(run(&series, &tree), (0, Vec::new()), "the first recording is still listed");
        assert_eq!((series.left(), series.take_ended()), (2, None));
        tree.children[0].children.remove(0);
        assert_eq!(run(&series, &tree), (1, vec![Danger::DeleteRecording]));
        assert_eq!(series.left(), 1);
        tree.children[0].children.remove(0);
        assert_eq!(run(&series, &tree), (0, Vec::new()));
        assert_eq!(series.take_ended(), Some(Ended::Done(2)));
        assert_eq!(series.take_ended(), None, "it is read once");
    }

    #[test]
    fn an_unknown_recording_is_skipped() {
        let series = Series::new([9]);
        assert_eq!(run(&series, &console(&[1])), (0, Vec::new()));
        assert_eq!(series.take_ended(), Some(Ended::Done(0)));
    }
}
