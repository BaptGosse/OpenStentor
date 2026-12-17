//! The commands of the interface that concern the soundboard of this computer. They need no
//! console, so they are answered before one is looked for.

use serde_json::{Value as Json, json};

use super::error::{ApiError, ErrorCode};
use super::exec::Access;
use super::types::Command;
use crate::soundboard::{self, Fault, Gesture};

/// True for the commands this module answers.
pub fn is_tile_command(command: &Command) -> bool {
    matches!(command, Command::Sounds | Command::SoundPlay { .. } | Command::SoundStop { .. })
}

fn error_of(fault: Fault, access: Access) -> ApiError {
    let code = match &fault {
        Fault::Unknown(_) => ErrorCode::UnknownSound,
        Fault::Several(_) => ErrorCode::InvalidParams,
        Fault::Gone { .. } | Fault::Refused(_) => ErrorCode::Failed,
    };
    ApiError::new(code, fault.text(access == Access::Local))
}

/// The answer to `command`, or `None` when it is not about the soundboard.
pub fn answer(command: &Command, access: Access) -> Option<Result<Json, ApiError>> {
    match command {
        Command::Sounds => Some(Ok(list(access))),
        Command::SoundPlay { name } => Some(play(name, access)),
        Command::SoundStop { name } => Some(stop(name.as_deref(), access)),
        _ => None,
    }
}

fn play(name: &str, access: Access) -> Result<Json, ApiError> {
    let id = soundboard::resolve(name).map_err(|f| error_of(f, access))?;
    soundboard::trigger(id, Gesture::Whole).map_err(|f| error_of(f, access))?;
    Ok(json!({ "ok": true }))
}

fn stop(name: Option<&str>, access: Access) -> Result<Json, ApiError> {
    let id = name.map(soundboard::resolve).transpose().map_err(|f| error_of(f, access))?;
    Ok(json!({ "ok": true, "stopped": soundboard::stop(id) }))
}

/// The pages and their tiles. The files are named on the local socket only.
fn list(access: Access) -> Json {
    let board = soundboard::snapshot();
    let running = soundboard::running();
    let pages: Vec<Json> = board
        .pages
        .iter()
        .enumerate()
        .map(|(number, page)| {
            let tiles: Vec<Json> = page
                .tiles
                .iter()
                .map(|tile| {
                    let play = board.play_of(tile);
                    let mut entry = json!({
                        "name": tile.name,
                        "mode": tile.mode,
                        "volume": tile.volume,
                        "playing": soundboard::status_of(&play, &running).playing,
                        "gone": soundboard::is_gone(&tile.file),
                    });
                    if access == Access::Local {
                        entry["file"] = json!(tile.file.display().to_string());
                    }
                    entry
                })
                .collect();
            json!({ "page": number + 1, "name": page.name, "tiles": tiles })
        })
        .collect();
    json!({ "output": board.output, "pages": pages })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_sound_commands_are_answered_here() {
        assert!(is_tile_command(&Command::Sounds));
        assert!(is_tile_command(&Command::SoundPlay { name: "Horn".into() }));
        assert!(is_tile_command(&Command::SoundStop { name: None }));
        assert!(!is_tile_command(&Command::Version));
        assert!(answer(&Command::Version, Access::Local).is_none());
    }

    #[test]
    fn faults_become_the_errors_of_the_interface() {
        let local = Access::Local;
        assert_eq!(error_of(Fault::Unknown("x".into()), local).code, ErrorCode::UnknownSound);
        assert_eq!(error_of(Fault::Several("x".into()), local).code, ErrorCode::InvalidParams);
        let gone = Fault::Gone { name: "x".into(), file: "/x.wav".into() };
        assert_eq!(error_of(gone.clone(), local).code, ErrorCode::Failed);
        assert_eq!(error_of(Fault::Refused("busy".into()), local).code, ErrorCode::Failed);
        assert!(error_of(gone.clone(), local).message.contains("/x.wav"));
        assert!(!error_of(gone, Access::Network).message.contains("/x.wav"));
    }

    #[test]
    fn a_tile_nobody_called_that_is_unknown() {
        let error = play("A tile that is nowhere on this board 7f3a", Access::Local).expect_err("unknown");
        assert_eq!(error.code, ErrorCode::UnknownSound);
        assert!(error.message.contains("7f3a"));
    }

    #[test]
    fn the_commands_travel_as_json() {
        let play: Command =
            serde_json::from_str(r#"{"method":"sound.play","params":{"name":"Horn"}}"#).expect("play");
        assert_eq!(play, Command::SoundPlay { name: "Horn".into() });
        let stop: Command = serde_json::from_str(r#"{"method":"sound.stop","params":{}}"#).expect("stop");
        assert_eq!(stop, Command::SoundStop { name: None });
        let list: Command = serde_json::from_str(r#"{"method":"sounds.list"}"#).expect("list");
        assert_eq!(list, Command::Sounds);
    }
}
