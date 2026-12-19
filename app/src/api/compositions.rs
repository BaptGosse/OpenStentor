//! The commands about the compositions kept on this computer: list them, run one, stop it, answer
//! its question. They need no console, so they are answered before one is looked for, like the
//! soundboard ([`super::tiles`]). What a composition does goes through the same commands as the
//! other bridges, so nothing here widens what a client may do beyond running what the person made.

use serde::Serialize;
use serde_json::{Value as Json, json};

use super::error::{ApiError, ErrorCode};
use super::exec::Access;
use super::types::{Command, CompositionEntry, CompositionInfo, CompositionsInfo};
use crate::compositions::run::{Running, runner};
use crate::compositions::{self, Compositions, Reference};

/// True for the commands this module answers.
pub fn is_composition_command(command: &Command) -> bool {
    matches!(
        command,
        Command::Compositions
            | Command::CompositionRun { .. }
            | Command::CompositionStop
            | Command::CompositionAnswer { .. }
    )
}

fn to_json<T: Serialize>(value: &T) -> Json {
    serde_json::to_value(value).unwrap_or(Json::Null)
}

fn invalid(message: impl Into<String>) -> ApiError {
    ApiError::new(ErrorCode::InvalidParams, message)
}

/// What a request names: the number, or the name; both is refused.
pub fn reference(id: Option<u32>, name: Option<&str>) -> Result<Reference, ApiError> {
    match (id, name.map(str::trim).filter(|n| !n.is_empty())) {
        (Some(_), Some(_)) => Err(invalid("give either `id` or `name`, not both")),
        (Some(id), None) => Ok(Reference::Id(id)),
        (None, Some(name)) => Ok(Reference::Name(name.to_string())),
        (None, None) => {
            Err(invalid("`id` or `name` of the composition is needed; compositions.list shows them"))
        }
    }
}

fn running_info(running: &Running) -> CompositionInfo {
    CompositionInfo {
        id: running.id,
        name: running.name.clone(),
        state: if running.asking.is_some() { "waiting" } else { "step" }.into(),
        step: u32::try_from(running.at).unwrap_or(u32::MAX),
        steps: u32::try_from(running.total).unwrap_or(u32::MAX),
        text: running.text.clone(),
    }
}

/// The list of the compositions and the one that runs.
pub fn list(all: &Compositions, running: Option<&Running>) -> CompositionsInfo {
    CompositionsInfo {
        compositions: all
            .list
            .iter()
            .map(|c| CompositionEntry {
                id: c.id,
                name: c.name.clone(),
                colour: c.colour,
                steps: u32::try_from(c.steps.len()).unwrap_or(u32::MAX),
                running: running.is_some_and(|r| r.id == c.id),
            })
            .collect(),
        running: running.map(running_info),
    }
}

/// The answer to `command`, or `None` when it is not about the compositions.
pub fn answer(command: &Command, _access: Access) -> Option<Result<Json, ApiError>> {
    Some(match command {
        Command::Compositions => Ok(to_json(&list(&compositions::snapshot(), runner().running().as_ref()))),
        Command::CompositionRun { id, name } => run(*id, name.as_deref()),
        Command::CompositionStop => {
            let was = runner().running().is_some();
            runner().stop();
            Ok(json!({ "ok": true, "stopped": was }))
        }
        Command::CompositionAnswer { yes } => {
            if runner().answer(*yes) {
                Ok(json!({ "ok": true }))
            } else {
                Err(ApiError::new(ErrorCode::WrongState, "no composition is waiting for an answer"))
            }
        }
        _ => return None,
    })
}

fn run(id: Option<u32>, name: Option<&str>) -> Result<Json, ApiError> {
    let wanted = reference(id, name)?;
    let Some(found) = compositions::find(&wanted) else {
        return Err(invalid("no such composition; compositions.list shows them"));
    };
    let started = runner().start(&wanted).map_err(|why| ApiError::new(ErrorCode::WrongState, why))?;
    Ok(json!({ "ok": true, "id": started.id, "name": found.name, "steps": started.steps }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compositions::Task;

    fn sample() -> Compositions {
        let mut all = Compositions::default();
        let a = all.add("Interview").expect("added");
        all.insert_step(a, 0, Task::Wait { ms: 10 });
        all.add("Pause").expect("added");
        all
    }

    #[test]
    fn the_methods_are_the_ones_of_the_documentation() {
        for (method, params) in [
            ("compositions.list", json!({})),
            ("composition.run", json!({ "name": "Interview" })),
            ("composition.run", json!({ "id": 3 })),
            ("composition.stop", json!({})),
            ("composition.answer", json!({ "yes": true })),
        ] {
            let command = super::super::dispatch::parse_command(method, Some(params)).expect(method);
            assert!(is_composition_command(&command), "{method}");
        }
        assert!(!Command::Compositions.is_write());
        assert!(Command::CompositionRun { id: Some(1), name: None }.is_write());
        assert!(Command::CompositionStop.is_write());
    }

    #[test]
    fn a_request_names_one_composition() {
        assert_eq!(reference(Some(3), None).expect("id"), Reference::Id(3));
        assert_eq!(reference(None, Some(" Pause ")).expect("name"), Reference::Name("Pause".into()));
        assert!(reference(None, None).is_err());
        assert!(reference(None, Some("  ")).is_err());
        assert!(reference(Some(1), Some("Pause")).is_err());
    }

    #[test]
    fn the_list_says_which_one_runs() {
        let all = sample();
        let running = Running {
            id: all.list[0].id,
            name: "Interview".into(),
            at: 1,
            total: 1,
            text: "Wait".into(),
            asking: None,
        };
        let info = list(&all, Some(&running));
        assert_eq!(info.compositions.len(), 2);
        assert!(info.compositions[0].running && !info.compositions[1].running);
        assert_eq!(info.compositions[0].steps, 1);
        assert_eq!(info.running.as_ref().map(|r| r.state.as_str()), Some("step"));
        let asking = Running { asking: Some("On air?".into()), ..running };
        assert_eq!(list(&all, Some(&asking)).running.map(|r| r.state), Some("waiting".into()));
        assert_eq!(list(&all, None).running, None);
    }

    #[test]
    fn the_list_is_json_with_the_names_of_the_documentation() {
        let value = to_json(&list(&sample(), None));
        assert_eq!(value["compositions"][1]["name"], json!("Pause"));
        assert!(value["compositions"][0]["id"].is_u64());
        assert!(value["running"].is_null());
    }

    #[test]
    fn a_progress_event_is_on_the_compositions_topic() {
        use super::super::types::{Event, Topic};
        let event = Event::Composition(CompositionInfo {
            id: 1,
            name: "Pause".into(),
            state: "step".into(),
            step: 2,
            steps: 3,
            text: "Wait 1 s".into(),
        });
        assert_eq!(event.topic(), Topic::Compositions);
        assert_eq!(Topic::from_name("compositions"), Some(Topic::Compositions));
        let json = serde_json::to_value(&event).expect("json");
        assert_eq!(json["topic"], json!("composition"));
        assert_eq!(json["state"], json!("step"));
    }
}
