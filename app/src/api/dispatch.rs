//! JSON-RPC 2.0 front of the interface, shared by every transport.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::time::{Duration, Instant};

use openstentor_device::recordings::DELETE_PATIENCE;
use openstentor_device::{ExportOptions, Show};
use serde_json::{Value as Json, json};

use super::error::{ApiError, ErrorCode};
use super::exec::{self, Access, Context, Outcome, Snapshot};
use super::hub::{Feed, Filter, Whose};
use super::midi::MidiOut;
use super::roster::{Entry, Roster};
use super::types::Command;
use crate::deletion::{Ended, Series};
use crate::fleet::SessionId;
use crate::pad_save;
use crate::shows;
use crate::worker::Command as WorkerCommand;

/// The answer when a recording stays on the console after it was asked to leave.
pub fn not_deleted(uid: i64) -> ApiError {
    ApiError::new(
        ErrorCode::Failed,
        format!("the recording {uid} is still on the console after a few seconds; nothing else was deleted"),
    )
}

/// How long a request may wait for the worker to save a show.
const SAVE_TIMEOUT: Duration = Duration::from_secs(10);
/// How long a request may wait for the sound of a pad to be read from the console and saved.
pub const PAD_SAVE_TIMEOUT: Duration = Duration::from_secs(300);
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
    feed: Arc<Feed>,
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
        self.feed.unsubscribe(self.id);
    }
}

pub struct Api {
    roster: Arc<Roster>,
    shows_dir: PathBuf,
    show_window: Box<dyn Fn() + Send + Sync>,
    midi: MidiOut,
    pad_saves: AtomicU64,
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
        roster: Arc<Roster>,
        shows_dir: PathBuf,
        show_window: impl Fn() + Send + Sync + 'static,
    ) -> Arc<Api> {
        Arc::new(Api {
            roster,
            shows_dir,
            show_window: Box::new(show_window),
            midi: MidiOut,
            pad_saves: AtomicU64::new(pad_save::API_ID_BASE),
        })
    }

    pub fn roster(&self) -> &Arc<Roster> {
        &self.roster
    }

    /// Registers a client. Events it subscribes to are pushed into `outbox`.
    pub fn open_session(&self, outbox: Outbox) -> Session {
        let sink_box = outbox.clone();
        let feed = self.roster.feed().clone();
        let id = feed.subscribe(Filter::none(), Box::new(move |notice| sink_box.send(notice.json.clone())));
        Session { feed, id, outbox }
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
        let result = take_console(object.remove("params")).and_then(|(console, params)| {
            let command = parse_command(&method, params)?;
            self.execute_on(console.as_deref(), command, session, access)
        });
        let id = id?;
        Some(match result {
            Ok(value) => json!({ "jsonrpc": "2.0", "id": id, "result": value }).to_string(),
            Err(e) => error_response(id, &e),
        })
    }

    /// Runs a command on the console shown. `session` is needed for event subscriptions only.
    pub fn execute(
        &self,
        command: Command,
        session: Option<&Session>,
        access: Access,
    ) -> Result<Json, ApiError> {
        self.execute_on(None, command, session, access)
    }

    /// Runs a command on the console called `console`, or on the one shown when that is safe.
    pub fn execute_on(
        &self,
        console: Option<&str>,
        command: Command,
        session: Option<&Session>,
        access: Access,
    ) -> Result<Json, ApiError> {
        if let Some(answer) = super::tiles::answer(&command, access) {
            return answer;
        }
        if let Some(answer) = super::broadcast::answer(&command, access) {
            return answer;
        }
        if let Some(answer) = super::compositions::answer(&command, access) {
            return answer;
        }
        let every = console == Some(EVERY_CONSOLE) && matches!(command, Command::Subscribe(_));
        let console = console.filter(|_| !every);
        let entry = self.roster.target(&command, console)?;
        let whose = match console {
            _ if every => Whose::All,
            Some(_) => Whose::One(entry.remote.id()),
            None => Whose::Shown,
        };
        self.run_on(&entry, whose, command, session, access)
    }

    /// Runs a command on the console of the session `id`, which was chosen before: never on another one
    /// shown meanwhile. What cannot be taken back is refused, as for a command that names no console,
    /// while several consoles are connected.
    pub fn execute_at(&self, id: SessionId, command: Command, access: Access) -> Result<Json, ApiError> {
        if let Some(answer) = super::tiles::answer(&command, access) {
            return answer;
        }
        if let Some(answer) = super::broadcast::answer(&command, access) {
            return answer;
        }
        if let Some(answer) = super::compositions::answer(&command, access) {
            return answer;
        }
        self.roster.refuse_unnamed(&command)?;
        let entry = self
            .roster
            .entry(id)
            .ok_or_else(|| ApiError::new(ErrorCode::NotConnected, "this console is no longer known"))?;
        self.run_on(&entry, Whose::One(id), command, None, access)
    }

    fn run_on(
        &self,
        entry: &Arc<Entry>,
        whose: Whose,
        command: Command,
        session: Option<&Session>,
        access: Access,
    ) -> Result<Json, ApiError> {
        let snap = entry.hub.snapshot();
        let ctx = Context { access, shows_dir: &self.shows_dir };
        match exec::run(&command, &snap, &ctx)? {
            Outcome::Done(value) => Ok(value),
            Outcome::Consoles => {
                serde_json::to_value(self.roster.list(access == Access::Local)).map_err(internal)
            }
            Outcome::Edit { edit, result } => {
                send(entry, WorkerCommand::Edit(edit))?;
                Ok(result)
            }
            Outcome::SaveShow { include_credentials, output } => {
                let path = match output {
                    Some(dir) => save_snapshot(&snap, &dir, include_credentials)?,
                    None => {
                        let mark = entry.hub.saved_mark();
                        send(entry, WorkerCommand::SaveShow { include_sensitive: include_credentials })?;
                        entry.hub.wait_saved(mark, SAVE_TIMEOUT)?
                    }
                };
                Ok(saved_json(&path, access))
            }
            Outcome::PadSave { index, cut, output } => {
                let folder = output.unwrap_or_else(pad_save::default_folder);
                let id = self.pad_saves.fetch_add(1, Ordering::Relaxed);
                let request = pad_save::Request { id, target: pad_save::Target::Pad(index), cut, folder };
                send(entry, WorkerCommand::SavePadSounds(request))?;
                let saved = entry.hub.wait_pads_saved(id, PAD_SAVE_TIMEOUT)?;
                pads_saved_json(&saved, access)
            }
            Outcome::Delete { uids } => {
                let waited = Instant::now();
                let limit = DELETE_PATIENCE * u32::try_from(uids.len()).unwrap_or(u32::MAX) + DELETE_PATIENCE;
                let series = Series::new(uids);
                loop {
                    send(entry, WorkerCommand::EditGuarded(series.step()))?;
                    std::thread::sleep(Duration::from_millis(150));
                    match series.take_ended() {
                        Some(Ended::Done(n)) => return Ok(json!({ "ok": true, "deleted": n })),
                        Some(Ended::Failed(uid)) => return Err(not_deleted(uid)),
                        None if waited.elapsed() > limit => {
                            return Err(ApiError::new(ErrorCode::Timeout, "the console did not answer"));
                        }
                        None => {}
                    }
                }
            }
            Outcome::AppShow => {
                (self.show_window)();
                Ok(json!({ "ok": true }))
            }
            Outcome::MidiNote { channel, note, velocity, duration_ms } => {
                let owner = entry.remote.seat().owner();
                self.midi.send_note(owner.as_ref(), channel, note, velocity, duration_ms)?;
                Ok(json!({ "ok": true }))
            }
            Outcome::Subscribe(filter) => {
                let session = session.ok_or_else(subscription_needs_connection)?;
                session.feed.set_filter(session.id, Filter { whose, ..filter });
                Ok(json!({ "subscribed": true }))
            }
            Outcome::Unsubscribe => {
                let session = session.ok_or_else(subscription_needs_connection)?;
                session.feed.set_filter(session.id, Filter::none());
                Ok(json!({ "subscribed": false }))
            }
        }
    }
}

/// `console` value that asks for the events of every console.
const EVERY_CONSOLE: &str = "*";

fn internal(e: serde_json::Error) -> ApiError {
    ApiError::new(ErrorCode::Internal, e.to_string())
}

fn send(entry: &Entry, command: WorkerCommand) -> Result<(), ApiError> {
    if entry.remote.send(command) {
        return Ok(());
    }
    Err(ApiError::new(ErrorCode::Internal, "the session of this console has stopped"))
}

/// Takes the console out of the parameters of a request: its name, its number or its key.
fn take_console(params: Option<Json>) -> Result<(Option<String>, Option<Json>), ApiError> {
    let Some(Json::Object(mut params)) = params else { return Ok((None, params)) };
    let console = match params.remove("console") {
        None | Some(Json::Null) => None,
        Some(Json::String(name)) => Some(name),
        Some(Json::Number(number)) => Some(number.to_string()),
        Some(_) => {
            let why = "console must be a name, a number or a key";
            return Err(ApiError::new(ErrorCode::InvalidParams, why));
        }
    };
    Ok((console, Some(Json::Object(params))))
}

fn subscription_needs_connection() -> ApiError {
    ApiError::new(ErrorCode::Unsupported, "events need a connection that stays open")
}

pub fn saved_json(path: &Path, access: Access) -> Json {
    let file = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    json!({ "file": file, "path": (access == Access::Local).then(|| path.display().to_string()) })
}

/// The answer of a save of pad sounds: the folder and the files (paths on the local socket only),
/// and what was not saved. Nothing saved at all is a failure.
pub fn pads_saved_json(saved: &pad_save::Saved, access: Access) -> Result<Json, ApiError> {
    if saved.files.is_empty() {
        return Err(ApiError::new(ErrorCode::Failed, saved.message()));
    }
    let local = access == Access::Local;
    let files: Vec<Json> = saved
        .files
        .iter()
        .map(|path| {
            if local {
                json!(path.display().to_string())
            } else {
                json!(path.file_name().map(|n| n.to_string_lossy().into_owned()))
            }
        })
        .collect();
    let skipped: Vec<Json> =
        saved.skipped.iter().map(|s| json!({ "name": s.name, "reason": s.why })).collect();
    Ok(
        json!({ "folder": local.then(|| saved.folder.display().to_string()), "files": files, "skipped": skipped }),
    )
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

    #[test]
    fn the_console_is_taken_out_of_the_parameters() {
        let take = |params: Json| take_console(Some(params)).map_err(|e| e.code);
        let rest = Some(json!({"channel": 1}));
        assert_eq!(
            take(json!({"channel": 1, "console": "Studio"})),
            Ok((Some("Studio".into()), rest.clone()))
        );
        assert_eq!(take(json!({"channel": 1, "console": 2})), Ok((Some("2".into()), rest.clone())));
        assert_eq!(take(json!({"channel": 1, "console": null})), Ok((None, rest)));
        assert_eq!(take(json!({"console": [1]})), Err(ErrorCode::InvalidParams));
        assert_eq!(take_console(None), Ok((None, None)));
    }
}
