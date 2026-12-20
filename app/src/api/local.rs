//! Runs commands against a console this process holds itself, for the command line when the
//! application is not running. The rules are the ones of the application ([`super::exec`]).

use std::path::PathBuf;
use std::time::Duration;

use openstentor_device::Transport;
use openstentor_device::place::Owner;
use serde_json::Value as Json;

use super::dispatch::{not_deleted, saved_json};
use super::error::{ApiError, ErrorCode};
use super::exec::{self, Access, Context, Outcome, Snapshot};
use super::midi::MidiOut;
use super::types::Command;
use crate::backend::Backend;
use crate::deletion::{Ended, Series};
use crate::worker::Link;

pub struct Local<T: Transport> {
    pub backend: Backend<T>,
    shows_dir: PathBuf,
    link: Link,
    owner: Option<Owner>,
}

fn failed(why: impl std::fmt::Display) -> ApiError {
    ApiError::new(ErrorCode::Failed, why.to_string())
}

impl<T: Transport> Local<T> {
    /// `owner` is the console behind `backend`; none for a simulated one.
    pub fn new(backend: Backend<T>, shows_dir: PathBuf, link: Link, owner: Option<Owner>) -> Self {
        Local { backend, shows_dir, link, owner }
    }

    pub fn snapshot(&self) -> Snapshot {
        Snapshot { link: self.link, detail: String::new(), state: self.backend.state() }
    }

    pub fn call(&mut self, command: &Command) -> Result<Json, ApiError> {
        if matches!(command, Command::SoundPlay { .. } | Command::SoundStop { .. }) {
            return Err(ApiError::new(
                ErrorCode::NotRunning,
                "the sounds of the soundboard play from the application, and it is not running: open OpenStentor first",
            ));
        }
        if super::compositions::is_composition_command(command) {
            return Err(ApiError::new(
                ErrorCode::NotRunning,
                "the compositions run from the application, and it is not running: open OpenStentor first",
            ));
        }
        if super::broadcast::is_broadcast_command(command) {
            return Err(ApiError::new(
                ErrorCode::NotRunning,
                "OBS, radio streaming, the local network and the mixes belong to the application, and it is not running: open OpenStentor first",
            ));
        }
        if let Some(answer) = super::tiles::answer(command, Access::Local) {
            return answer;
        }
        let snap = self.snapshot();
        let ctx = Context { access: Access::Local, shows_dir: &self.shows_dir };
        match exec::run(command, &snap, &ctx)? {
            Outcome::Done(value) => Ok(value),
            Outcome::Edit { edit, result } => {
                self.backend.edit(edit).map_err(failed)?;
                let _ = self.backend.pump(Duration::from_millis(150));
                Ok(result)
            }
            Outcome::SaveShow { include_credentials, output } => {
                let dir = output.unwrap_or_else(|| self.shows_dir.clone());
                let path = self.backend.export(&dir, include_credentials).map_err(failed)?;
                Ok(saved_json(&path, Access::Local))
            }
            Outcome::MidiNote { channel, note, velocity, duration_ms } => {
                MidiOut.play_note(self.owner.as_ref(), channel, note, velocity, duration_ms)?;
                Ok(serde_json::json!({ "ok": true }))
            }
            Outcome::Delete { uids } => {
                let series = Series::new(uids);
                loop {
                    self.backend.edit_guarded(series.step()).map_err(failed)?;
                    let _ = self.backend.pump(Duration::from_millis(150));
                    match series.take_ended() {
                        Some(Ended::Done(n)) => return Ok(serde_json::json!({ "ok": true, "deleted": n })),
                        Some(Ended::Failed(uid)) => return Err(not_deleted(uid)),
                        None => {}
                    }
                }
            }
            Outcome::PadSave { .. } => Err(ApiError::new(
                ErrorCode::NotRunning,
                "saving the sound of a pad needs the application, which reads it from the console when this computer has no copy of it: open OpenStentor first",
            )),
            Outcome::Consoles | Outcome::AppShow => Err(ApiError::new(
                ErrorCode::NotRunning,
                "only the application answers this, and it is not running",
            )),
            Outcome::Subscribe(_) | Outcome::Unsubscribe => {
                Err(ApiError::new(ErrorCode::Unsupported, "events need a connection that stays open"))
            }
        }
    }
}
