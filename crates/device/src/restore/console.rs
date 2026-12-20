//! Shows stored on the console itself: `SHOWS`, `CURRENTSHOW` and `SHOWCONTROL`.
//!
//! Only reading is offered. Which values switch, import or delete a show is not established:
//! `showControlImport` is "likely" in the protocol notes and made a console stop answering in a
//! noticeable share of trials, and `showControlNewFromDefault` restores the factory show. This
//! module therefore never builds a write; [`switch_show`] says so.

use std::fmt;

use openstentor_i18n::tr;
use openstentor_protocol::{Change, Node, Value};

/// Value of the show control properties when nothing is going on.
pub const IDLE: i64 = -1;

#[derive(Clone, Debug, PartialEq)]
pub struct CurrentShow {
    pub name: String,
    pub icon: Option<i64>,
    pub uuid: Option<String>,
}

/// One entry of `SHOWS`. The properties of these nodes have not been observed (the node is
/// empty on every dump), so they are kept as read, name and value.
#[derive(Clone, Debug, PartialEq)]
pub struct StoredShow {
    pub properties: Vec<(String, String)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlError {
    None,
    /// Export impossible: no drive to write to (`showControlLastError` 8, likely).
    NoDrive,
    Other(i64),
}

impl fmt::Display for ControlError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ControlError::None => f.write_str(&tr!("no error")),
            ControlError::NoDrive => f.write_str(&tr!("the console has no drive to export the show to")),
            ControlError::Other(code) => f.write_str(&tr!("the console reported error {code}", code = code)),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ShowControl {
    pub import: Option<i64>,
    pub delete: Option<i64>,
    pub export_import: Option<i64>,
    pub exporting: bool,
    pub updating: bool,
    /// The console asks desktop applications to wait.
    pub lockout: bool,
    pub progress: f64,
    pub last_error: ControlError,
}

impl ShowControl {
    /// True while the console is importing, exporting or creating a show.
    pub fn is_busy(&self) -> bool {
        self.import.is_some()
            || self.delete.is_some()
            || self.export_import.is_some()
            || self.exporting
            || self.updating
            || self.lockout
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ConsoleShows {
    pub current: Option<CurrentShow>,
    pub stored: Vec<StoredShow>,
    pub control: Option<ShowControl>,
}

fn active(node: &Node, key: &str) -> Option<i64> {
    node.prop(key).and_then(Value::as_i64).filter(|v| *v != IDLE)
}

fn flag(node: &Node, key: &str) -> bool {
    node.prop(key).and_then(Value::as_bool).unwrap_or(false)
}

fn plain(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        Value::Bool(b) => b.to_string(),
        other => other.as_f64().map_or_else(String::new, |n| n.to_string()),
    }
}

/// Reads the show nodes of the console state; `None` when it has none of them.
pub fn read(tree: &Node) -> Option<ConsoleShows> {
    let current = tree.find("CURRENTSHOW").map(|(_, n)| CurrentShow {
        name: n.prop("currentShowName").and_then(Value::as_str).unwrap_or_default().to_string(),
        icon: n.prop("currentShowIcon").and_then(Value::as_i64),
        uuid: n.prop("currentShowUUID").and_then(Value::as_str).map(str::to_string),
    });
    let stored: Vec<StoredShow> = tree
        .find("SHOWS")
        .map(|(_, shows)| {
            shows
                .children
                .iter()
                .map(|n| StoredShow {
                    properties: n.props.iter().map(|(k, v)| (k.clone(), plain(v))).collect(),
                })
                .collect()
        })
        .unwrap_or_default();
    let control = tree.find("SHOWCONTROL").map(|(_, n)| ShowControl {
        import: active(n, "showControlImport"),
        delete: active(n, "showControlDelete"),
        export_import: active(n, "showControlExportImport"),
        exporting: flag(n, "showControlExport"),
        updating: flag(n, "showControlUpdating"),
        lockout: flag(n, "showControlLockoutCentral"),
        progress: n.prop("showControlProgress").and_then(Value::as_f64).unwrap_or(0.0),
        last_error: match n.prop("showControlLastError").and_then(Value::as_i64) {
            None | Some(0) => ControlError::None,
            Some(8) => ControlError::NoDrive,
            Some(other) => ControlError::Other(other),
        },
    });
    if current.is_none() && stored.is_empty() && control.is_none() {
        return None;
    }
    Some(ConsoleShows { current, stored, control })
}

/// The write that switches to another stored show: not established, so always an error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotEstablished;

impl fmt::Display for NotEstablished {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&tr!(
            "switching shows from the computer is not supported: the console properties that do it are not confirmed and can make it stop answering"
        ))
    }
}

impl std::error::Error for NotEstablished {}

pub fn switch_show(_tree: &Node, _index: usize) -> Result<Change, NotEstablished> {
    Err(NotEstablished)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::simulator::SimulatedConsole;

    #[test]
    fn the_show_nodes_of_a_console_are_read() {
        let tree = SimulatedConsole::realistic().tree.expect("tree");
        let shows = read(&tree).expect("shows");
        assert_eq!(shows.current.as_ref().map(|c| c.name.as_str()), Some("Studio"));
        assert!(shows.stored.is_empty());
        let control = shows.control.expect("control");
        assert!(!control.is_busy());
        assert_eq!(control.last_error, ControlError::NoDrive);
    }

    #[test]
    fn busy_states_are_seen_and_no_write_is_offered() {
        let mut tree = SimulatedConsole::realistic().tree.expect("tree");
        let (path, _) = tree.find("SHOWCONTROL").expect("control");
        tree.at_mut(&path).expect("node").set("showControlImport", Value::Int(2));
        assert!(read(&tree).and_then(|s| s.control).expect("control").is_busy());
        assert!(switch_show(&tree, 0).is_err());
        assert!(read(&Node::new("Rodecaster")).is_none());
    }
}
