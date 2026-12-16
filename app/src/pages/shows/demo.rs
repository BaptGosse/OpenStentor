//! States of the Shows page that a screenshot cannot reach by itself, on the demo console.

use std::path::Path;
use std::rc::Rc;
use std::time::Duration;

use openstentor_device::pads;
use openstentor_protocol::{Change, Node, Value};
use slint::ComponentHandle;

use crate::worker::{Command, SaveShow};
use crate::{AppWindow, ShowRestore, ShowsPage, UnderTest};

fn set(tree: &Node, node: &str, nth: usize, name: &str, value: Value) -> Option<Change> {
    let path = tree.children_named(node).nth(nth).map(|(i, _)| vec![i])?;
    Some(Change::PropertyChanged { path, name: name.into(), value })
}

fn rename_pads(tree: &Node, names: &[(&str, i32)]) -> Vec<Change> {
    let pads = pads::pads(tree).into_iter().filter(|p| p.index < 8).zip(names);
    pads.flat_map(|(pad, (name, colour))| [pads::rename_write(&pad, name), pads::colour_write(&pad, *colour)])
        .collect()
}

fn evening(tree: &Node) -> Vec<Change> {
    let mut changes = rename_pads(tree, &[("Opening", 8), ("Guest in", 5), ("Applause", 2), ("Break", 10)]);
    for (node, nth, name, value) in [
        ("INPUTSOURCE", 0, "inputColour", Value::String("ff35a7ff".into())),
        ("INPUTSOURCE", 1, "inputColour", Value::String("ff9b5cff".into())),
        ("INPUTSOURCE", 0, "inputMicrophoneGain", Value::Int(22)),
        ("CHANNEL", 0, "compressorOn", Value::Bool(false)),
        ("CHANNEL", 1, "eqOn", Value::Bool(false)),
        ("CHANNEL", 2, "channelOutputMute", Value::Bool(true)),
        ("GUI", 0, "screenBrightness", Value::Int(90)),
    ] {
        changes.extend(set(tree, node, nth, name, value));
    }
    changes
}

/// Saves two setups, then brings the page to `state`: `library`, `backups`, `plan`, `changes`,
/// `compare`, `running`, `result` or `stopped`. Returns how long that takes.
pub fn show(ui: &AppWindow, state: &str, shows_dir: &Path, send: impl Fn(Command) + 'static) -> Duration {
    let send = Rc::new(send);
    if super::shows::list(shows_dir).is_empty() {
        let save = |name: &str, notes: &str, tags: &[&str]| {
            send(Command::SaveShowWith(SaveShow {
                name: Some(name.into()),
                notes: notes.into(),
                tags: tags.iter().map(|t| (*t).to_string()).collect(),
                ..SaveShow::default()
            }));
        };
        save("Solo", "The setup of every day.", &["stream"]);
        send(Command::Edit(Box::new(evening)));
        save("Two guests", "Lea on 2, Karim on 3.\nKaraoke pads on bank 1.", &["podcast", "guests"]);
    } else {
        send(Command::Edit(Box::new(evening)));
    }
    let at = |ms: u64, action: Box<dyn Fn(&AppWindow)>| {
        let weak = ui.as_weak();
        slint::Timer::single_shot(Duration::from_millis(ms), move || {
            if let Some(ui) = weak.upgrade() {
                action(&ui);
            }
        });
    };
    let solo = |ui: &AppWindow| {
        let path = super::with(ui, |s| s.library.iter().find(|i| i.name == "Solo").map(|i| i.path.clone()));
        if let Some(path) = path {
            ui.global::<ShowsPage>().invoke_select(path.to_string_lossy().as_ref().into());
        }
    };
    at(800, Box::new(|ui| ui.global::<UnderTest>().set_restore(true)));
    at(900, Box::new(solo));
    let confirm = |ui: &AppWindow| {
        let panel = ui.global::<ShowRestore>();
        panel.set_slow(true);
        panel.invoke_confirm(panel.get_path());
    };
    let compare = |restore: bool| {
        move |ui: &AppWindow| {
            let path = ui.global::<ShowsPage>().get_selected().path;
            ui.global::<ShowRestore>().invoke_compare(path, restore);
        }
    };
    match state {
        "backups" => at(1000, Box::new(|ui| ui.global::<ShowsPage>().set_backups_open(true))),
        "compare" => at(1000, Box::new(compare(false))),
        "plan" | "changes" | "running" | "result" | "stopped" => at(1000, Box::new(compare(true))),
        _ => {}
    }
    match state {
        "changes" => at(2500, Box::new(|ui| ui.global::<ShowRestore>().set_details(true))),
        "running" | "result" | "stopped" => at(2500, Box::new(confirm)),
        _ => {}
    }
    match state {
        "running" => Duration::from_millis(2200),
        "stopped" => {
            at(3700, Box::new(|ui| ui.global::<ShowRestore>().invoke_cancel()));
            Duration::from_millis(5000)
        }
        "result" => Duration::from_millis(10_000),
        _ => Duration::from_millis(1600),
    }
}
