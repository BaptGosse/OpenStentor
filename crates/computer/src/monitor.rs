//! Keeps a [`Graph`] up to date from `pw-dump --monitor`, and survives PipeWire restarts.

use std::io::{BufReader, Read};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::Duration;

use serde_json::Value;

use crate::error::Error;
use crate::graph::Graph;
use crate::tools::{Tool, Tools};

/// What happened to the connection or the graph.
#[derive(Debug)]
pub enum MonitorEvent {
    /// The first full dump of a connection arrived.
    Connected,
    /// The graph changed; sent once until [`Monitor::graph`] is called.
    Updated,
    /// PipeWire restarted: the graph was rebuilt from scratch.
    Restarted,
    /// The connection was lost; the monitor retries by itself.
    Disconnected(String),
    /// The monitor cannot run, for example because `pw-dump` is missing.
    Fatal(Error),
}

struct Shared {
    graph: Mutex<Graph>,
    dirty: AtomicBool,
    stop: AtomicBool,
    child: Mutex<Option<Child>>,
}

impl Shared {
    fn graph(&self) -> MutexGuard<'_, Graph> {
        self.graph.lock().unwrap_or_else(|p| p.into_inner())
    }
}

/// Follows the PipeWire graph in a background thread.
pub struct Monitor {
    shared: Arc<Shared>,
    events: Receiver<MonitorEvent>,
    thread: Option<JoinHandle<()>>,
}

/// Reads a stream of dump arrays into `graph`, calling `emit` for each event.
///
/// The first array is a full dump; the next ones are updates. Returns when the stream ends or
/// holds something that is not JSON.
pub fn consume<R: Read>(
    reader: R,
    graph: &Mutex<Graph>,
    mut emit: impl FnMut(MonitorEvent),
) -> Result<(), Error> {
    let stream = serde_json::Deserializer::from_reader(BufReader::new(reader)).into_iter::<Value>();
    let mut first = true;
    for value in stream {
        let value = value.map_err(|e| Error::Parse(e.to_string()))?;
        let Some(objects) = value.as_array() else { continue };
        let mut guard = graph.lock().unwrap_or_else(|p| p.into_inner());
        if first {
            guard.apply_snapshot(objects);
            drop(guard);
            first = false;
            emit(MonitorEvent::Connected);
            continue;
        }
        let applied = guard.apply_update(objects);
        drop(guard);
        if applied.restarted {
            emit(MonitorEvent::Restarted);
        }
        emit(MonitorEvent::Updated);
    }
    Ok(())
}

impl Monitor {
    /// Starts following the graph with `pw-dump --monitor`.
    pub fn start(tools: &Tools) -> Result<Monitor, Error> {
        let program = tools.path(Tool::PwDump)?.to_path_buf();
        Ok(Monitor::start_command(program, vec!["--monitor".into(), "--no-colors".into()]))
    }

    /// Starts following the output of any command that prints dump arrays; used by tests.
    pub fn start_command(program: PathBuf, args: Vec<String>) -> Monitor {
        let shared = Arc::new(Shared {
            graph: Mutex::new(Graph::new()),
            dirty: AtomicBool::new(false),
            stop: AtomicBool::new(false),
            child: Mutex::new(None),
        });
        let (tx, events) = channel();
        let thread = {
            let shared = Arc::clone(&shared);
            std::thread::spawn(move || run(&shared, &program, &args, &tx))
        };
        Monitor { shared, events, thread: Some(thread) }
    }

    /// Copy of the current graph; re-arms the `Updated` event.
    pub fn graph(&self) -> Graph {
        self.shared.dirty.store(false, Ordering::SeqCst);
        self.shared.graph().clone()
    }

    pub fn events(&self) -> &Receiver<MonitorEvent> {
        &self.events
    }
}

impl Drop for Monitor {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::SeqCst);
        if let Ok(mut child) = self.shared.child.lock()
            && let Some(child) = child.as_mut()
        {
            let _ = child.kill();
        }
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn send(tx: &Sender<MonitorEvent>, shared: &Shared, event: MonitorEvent) {
    if matches!(event, MonitorEvent::Updated) && shared.dirty.swap(true, Ordering::SeqCst) {
        return;
    }
    let _ = tx.send(event);
}

fn run(shared: &Arc<Shared>, program: &PathBuf, args: &[String], tx: &Sender<MonitorEvent>) {
    let mut delay = Duration::from_millis(500);
    let mut connected_before = false;
    while !shared.stop.load(Ordering::SeqCst) {
        let spawned = Command::new(program)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn();
        let mut child = match spawned {
            Ok(child) => child,
            Err(source) => {
                let tool = Tool::PwDump;
                let error = if source.kind() == std::io::ErrorKind::NotFound {
                    Error::MissingTool { tool }
                } else {
                    Error::Spawn { tool, source }
                };
                let _ = tx.send(MonitorEvent::Fatal(error));
                return;
            }
        };
        let stdout = child.stdout.take();
        if let Ok(mut slot) = shared.child.lock() {
            *slot = Some(child);
        }
        let mut got_data = false;
        let result = match stdout {
            Some(out) => consume(out, &shared.graph, |event| {
                got_data = true;
                match event {
                    MonitorEvent::Connected if connected_before => {
                        send(tx, shared, MonitorEvent::Restarted);
                        send(tx, shared, MonitorEvent::Connected);
                    }
                    other => send(tx, shared, other),
                }
            }),
            None => Ok(()),
        };
        if let Ok(mut slot) = shared.child.lock()
            && let Some(mut child) = slot.take()
        {
            let _ = child.kill();
            let _ = child.wait();
        }
        if shared.stop.load(Ordering::SeqCst) {
            return;
        }
        if got_data {
            connected_before = true;
            delay = Duration::from_millis(500);
        }
        shared.graph().clear();
        let reason = match result {
            Ok(()) => "PipeWire closed the connection".to_owned(),
            Err(e) => e.to_string(),
        };
        send(tx, shared, MonitorEvent::Disconnected(reason));
        send(tx, shared, MonitorEvent::Updated);
        let mut waited = Duration::ZERO;
        while waited < delay && !shared.stop.load(Ordering::SeqCst) {
            std::thread::sleep(Duration::from_millis(50));
            waited += Duration::from_millis(50);
        }
        delay = (delay * 2).min(Duration::from_secs(8));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CORE1: &str = r#"{"id":0,"type":"PipeWire:Interface:Core","info":{"cookie":1,"version":"1.6.12"}}"#;
    const CORE2: &str = r#"{"id":0,"type":"PipeWire:Interface:Core","info":{"cookie":2,"version":"1.6.12"}}"#;

    fn node(id: u32) -> String {
        format!(
            r#"{{"id":{id},"type":"PipeWire:Interface:Node","info":{{"state":"idle","props":{{"node.name":"n{id}","object.serial":{id}}}}}}}"#
        )
    }

    fn run_stream(text: &str) -> (Graph, Vec<String>) {
        let graph = Mutex::new(Graph::new());
        let mut events = Vec::new();
        consume(text.as_bytes(), &graph, |e| events.push(format!("{e:?}"))).unwrap();
        (graph.into_inner().unwrap(), events)
    }

    #[test]
    fn follows_snapshot_then_updates() {
        let text = format!(
            "[{CORE1},{}]\n[{}]\n[{{\"id\":5,\"type\":\"PipeWire:Interface:Node\",\"info\":null}}]\n",
            node(5),
            node(6)
        );
        let (graph, events) = run_stream(&text);
        assert!(graph.node(5).is_none() && graph.node(6).is_some());
        assert_eq!(events, ["Connected", "Updated", "Updated"]);
    }

    #[test]
    fn a_new_cookie_inside_a_stream_is_a_restart() {
        let text = format!("[{CORE1},{}]\n[{CORE2},{}]\n", node(5), node(9));
        let (graph, events) = run_stream(&text);
        assert!(graph.node(5).is_none() && graph.node(9).is_some());
        assert_eq!(events, ["Connected", "Restarted", "Updated"]);
    }

    #[test]
    fn garbage_ends_the_stream_with_a_parse_error() {
        let graph = Mutex::new(Graph::new());
        let err = consume("[{\"id\":1}] oops".as_bytes(), &graph, |_| {}).unwrap_err();
        assert!(matches!(err, Error::Parse(_)));
    }

    #[cfg(unix)]
    #[test]
    fn monitor_reconnects_after_the_command_exits() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("dump.json");
        std::fs::write(&file, format!("[{CORE1},{}]", node(5))).unwrap();
        let monitor = Monitor::start_command("/bin/cat".into(), vec![file.to_string_lossy().into_owned()]);
        let mut seen = Vec::new();
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        while std::time::Instant::now() < deadline && !(seen.iter().any(|e| e == "Restarted")) {
            if let Ok(event) = monitor.events().recv_timeout(Duration::from_millis(200)) {
                seen.push(format!("{event:?}").split('(').next().unwrap_or_default().to_owned());
            }
        }
        assert!(seen.contains(&"Connected".to_owned()), "{seen:?}");
        assert!(seen.contains(&"Disconnected".to_owned()), "{seen:?}");
        assert!(seen.contains(&"Restarted".to_owned()), "{seen:?}");
    }

    #[test]
    fn a_missing_program_is_fatal() {
        let monitor = Monitor::start_command("/nonexistent/pw-dump".into(), vec![]);
        let event = monitor.events().recv_timeout(Duration::from_secs(5)).unwrap();
        assert!(matches!(event, MonitorEvent::Fatal(Error::MissingTool { .. })));
    }
}
