//! JSON-RPC 2.0 front of the interface, shared by every transport.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use opencaster_device::{ExportOptions, Show};
use serde_json::{Value as Json, json};

use super::error::{ApiError, ErrorCode};
use super::exec::{self, Access, Context, Outcome, Snapshot};
use super::hub::{Filter, Hub};
use super::midi::MidiOut;
use super::types::Command;
use crate::shows;
use crate::worker::Command as WorkerCommand;

/// How long a request may wait for the worker to save a show.
const SAVE_TIMEOUT: Duration = Duration::from_secs(10);
/// Messages kept for a client before it is considered too slow and dropped.
pub const QUEUE: usize = 256;

/// Queue towards one client. A full queue marks the client dead instead of blocking everyone.
#[derive(Clone)]
pub struct Outbox {
    tx: SyncSender<Arc<str>>,
    dead: Arc<AtomicBool>,
}

impl Outbox {
    pub fn new() -> (Outbox, Receiver<Arc<str>>) {
        let (tx, rx) = sync_channel(QUEUE);
        (Outbox { tx, dead: Arc::new(AtomicBool::new(false)) }, rx)
    }

    /// False when the client is too slow or gone.
    pub fn send(&self, text: Arc<str>) -> bool {
        if self.is_dead() || self.tx.try_send(text).is_err() {
            self.close();
            return false;
        }
        true
    }

    pub fn is_dead(&self) -> bool {
        self.dead.load(Ordering::Relaxed)
    }

    pub fn close(&self) {
        self.dead.store(true, Ordering::Relaxed);
    }

    /// The flag a writer thread checks, without keeping the queue open.
    pub fn dead_flag(&self) -> Arc<AtomicBool> {
        self.dead.clone()
    }
}

/// One connected client: its queue and its event subscription.
pub struct Session {
    hub: Arc<Hub>,
    id: u64,
    outbox: Outbox,
}

impl Session {
    pub fn outbox(&self) -> &Outbox {
        &self.outbox
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        self.hub.unsubscribe(self.id);
    }
}

pub struct Api {
    hub: Arc<Hub>,
    worker: Mutex<std::sync::mpsc::Sender<WorkerCommand>>,
    shows_dir: PathBuf,
    show_window: Box<dyn Fn() + Send + Sync>,
    midi: MidiOut,
}

fn error_response(id: Json, error: &ApiError) -> String {
    json!({ "jsonrpc": "2.0", "id": id, "error": error.to_rpc() }).to_string()
}

/// Reads a command from a method name and its `params`. Missing or empty params are accepted for
/// commands that need none or only optional ones.
pub fn parse_command(method: &str, params: Option<Json>) -> Result<Command, ApiError> {
    let empty = match &params {
        None | Some(Json::Null) => true,
        Some(Json::Object(o)) => o.is_empty(),
        Some(Json::Array(a)) => a.is_empty(),
        _ => false,
    };
    let attempts: Vec<Option<Json>> = if empty { vec![None, Some(json!({}))] } else { vec![params] };
    let mut first = None;
    for params in attempts {
        let mut body = serde_json::Map::new();
        body.insert("method".into(), Json::String(method.into()));
        if let Some(p) = params {
            body.insert("params".into(), p);
        }
        match serde_json::from_value::<Command>(Json::Object(body)) {
            Ok(command) => return Ok(command),
            Err(e) => {
                first.get_or_insert_with(|| e.to_string());
            }
        }
    }
    let message = first.unwrap_or_default();
    Err(if message.starts_with("unknown variant") {
        ApiError::new(ErrorCode::MethodNotFound, format!("unknown method \"{method}\""))
    } else {
        ApiError::new(ErrorCode::InvalidParams, message)
    })
}

impl Api {
    pub fn new(
        hub: Arc<Hub>,
        worker: std::sync::mpsc::Sender<WorkerCommand>,
        shows_dir: PathBuf,
        show_window: impl Fn() + Send + Sync + 'static,
    ) -> Arc<Api> {
        Arc::new(Api {
            hub,
            worker: Mutex::new(worker),
            shows_dir,
            show_window: Box::new(show_window),
            midi: MidiOut::default(),
        })
    }

    pub fn hub(&self) -> &Arc<Hub> {
        &self.hub
    }

    /// Registers a client. Events it subscribes to are pushed into `outbox`.
    pub fn open_session(&self, outbox: Outbox) -> Session {
        let sink_box = outbox.clone();
        let id =
            self.hub.subscribe(Filter::none(), Box::new(move |notice| sink_box.send(notice.json.clone())));
        Session { hub: self.hub.clone(), id, outbox }
    }

    /// Handles one request line and queues the answer; false when the client must be dropped.
    pub fn serve_line(&self, line: &str, session: &Session, access: Access) -> bool {
        match self.handle(line, Some(session), access) {
            Some(answer) => session.outbox.send(answer.into()),
            None => !session.outbox.is_dead(),
        }
    }

    /// Handles one JSON-RPC message; `None` for a notification, which gets no answer.
    pub fn handle(&self, line: &str, session: Option<&Session>, access: Access) -> Option<String> {
        let value: Json = match serde_json::from_str(line) {
            Ok(v) => v,
            Err(e) => {
                return Some(error_response(
                    Json::Null,
                    &ApiError::new(ErrorCode::ParseError, format!("not valid JSON: {e}")),
                ));
            }
        };
        let Json::Object(mut object) = value else {
            let why = "expected a JSON object; batch requests are not supported";
            return Some(error_response(Json::Null, &ApiError::new(ErrorCode::InvalidRequest, why)));
        };
        let id = object.remove("id");
        if id.as_ref().is_some_and(|i| !(i.is_string() || i.is_number() || i.is_null())) {
            let why = "id must be a string, a number or null";
            return Some(error_response(Json::Null, &ApiError::new(ErrorCode::InvalidRequest, why)));
        }
        let shown_id = id.clone().unwrap_or(Json::Null);
        if object.get("jsonrpc").and_then(Json::as_str) != Some("2.0") {
            let why = "missing \"jsonrpc\": \"2.0\"";
            return Some(error_response(shown_id, &ApiError::new(ErrorCode::InvalidRequest, why)));
        }
        let Some(Json::String(method)) = object.remove("method") else {
            let why = "missing \"method\"";
            return Some(error_response(shown_id, &ApiError::new(ErrorCode::InvalidRequest, why)));
        };
        let result = parse_command(&method, object.remove("params"))
            .and_then(|command| self.execute(command, session, access));
        let id = id?;
        Some(match result {
            Ok(value) => json!({ "jsonrpc": "2.0", "id": id, "result": value }).to_string(),
            Err(e) => error_response(id, &e),
        })
    }

    fn send(&self, command: WorkerCommand) -> Result<(), ApiError> {
        let sender = self.worker.lock().unwrap_or_else(|e| e.into_inner());
        sender.send(command).map_err(|_| ApiError::new(ErrorCode::Internal, "the console worker has stopped"))
    }

    /// Runs a command. `session` is needed for event subscriptions only.
    pub fn execute(
        &self,
        command: Command,
        session: Option<&Session>,
        access: Access,
    ) -> Result<Json, ApiError> {
        let snap = self.hub.snapshot();
        let ctx = Context { access, shows_dir: &self.shows_dir };
        match exec::run(&command, &snap, &ctx)? {
            Outcome::Done(value) => Ok(value),
            Outcome::Edit { edit, result } => {
                self.send(WorkerCommand::Edit(edit))?;
                Ok(result)
            }
            Outcome::SaveShow { include_credentials, output } => {
                let path = match output {
                    Some(dir) => save_snapshot(&snap, &dir, include_credentials)?,
                    None => {
                        let mark = self.hub.saved_mark();
                        self.send(WorkerCommand::SaveShow { include_sensitive: include_credentials })?;
                        self.hub.wait_saved(mark, SAVE_TIMEOUT)?
                    }
                };
                Ok(saved_json(&path, access))
            }
            Outcome::AppShow => {
                (self.show_window)();
                Ok(json!({ "ok": true }))
            }
            Outcome::MidiNote { channel, note, velocity, duration_ms } => {
                self.midi.send_note(channel, note, velocity, duration_ms)?;
                Ok(json!({ "ok": true }))
            }
            Outcome::Subscribe(filter) => {
                let session = session.ok_or_else(subscription_needs_connection)?;
                self.hub.set_filter(session.id, filter);
                Ok(json!({ "subscribed": true }))
            }
            Outcome::Unsubscribe => {
                let session = session.ok_or_else(subscription_needs_connection)?;
                self.hub.set_filter(session.id, Filter::none());
                Ok(json!({ "subscribed": false }))
            }
        }
    }
}

fn subscription_needs_connection() -> ApiError {
    ApiError::new(ErrorCode::Unsupported, "events need a connection that stays open")
}

pub fn saved_json(path: &Path, access: Access) -> Json {
    let file = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    json!({ "file": file, "path": (access == Access::Local).then(|| path.display().to_string()) })
}

/// Saves the show held in `snap` into `dir`.
pub fn save_snapshot(snap: &Snapshot, dir: &Path, include_credentials: bool) -> Result<PathBuf, ApiError> {
    let tree =
        snap.state.tree.as_deref().ok_or_else(|| {
            ApiError::new(ErrorCode::NotConnected, "the console state is not available yet")
        })?;
    let mut show = Show::from_tree(
        tree,
        &snap.state.device,
        snap.state.firmware.as_deref(),
        ExportOptions { include_sensitive: include_credentials },
    );
    shows::save(&mut show, dir)
        .map_err(|e| ApiError::new(ErrorCode::Failed, format!("could not save the show: {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::types::ChannelRef;

    #[test]
    fn methods_and_params_are_told_apart() {
        assert_eq!(parse_command("state.get", None), Ok(Command::State));
        assert_eq!(parse_command("state.get", Some(json!({}))), Ok(Command::State));
        assert_eq!(parse_command("state.get", Some(json!([]))), Ok(Command::State));
        assert_eq!(
            parse_command("show.save", None),
            Ok(Command::ShowSave { include_credentials: false, output: None })
        );
        assert_eq!(
            parse_command("channel.mute", Some(json!({"channel": 2, "muted": false}))),
            Ok(Command::ChannelMute { channel: ChannelRef::Number(2), muted: false })
        );
        assert_eq!(
            parse_command("nothing.here", None).err().map(|e| e.code),
            Some(ErrorCode::MethodNotFound)
        );
        assert_eq!(parse_command("channel.mute", None).err().map(|e| e.code), Some(ErrorCode::InvalidParams));
        assert_eq!(
            parse_command("show.save", Some(json!({"include_credentials": "yes"}))).err().map(|e| e.code),
            Some(ErrorCode::InvalidParams)
        );
    }
}
