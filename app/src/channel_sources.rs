//! Each channel of the console's multitrack as a microphone of its own for other software.
//!
//! On Linux PipeWire shows the multitrack as one input whose ports are called `AUX0` to `AUX19`.
//! For every channel that carries a fader or a mix, one `pw-loopback` process takes the channel's
//! ports from that input and offers them as an `Audio/Source` named after what the application
//! shows for it. Nothing is written to disk and no other stream is touched: the processes are
//! children of the application, stopped one by one when the choice changes, when the console goes
//! away and when the application quits.
//!
//! One process for each source, and not one filter chain or one module loaded through `pw-cli`:
//! a source can be renamed or removed alone, a crash of one leaves the others, the process dies
//! with the application and its PipeWire client with it, and the tool is the one PipeWire ships.

use std::collections::HashMap;
use std::io;
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use openstentor_i18n::tr;
use serde_json::Value;

use crate::meters::{Capture, CaptureKind, Source, Track, is_duo};

/// The program that makes a source.
pub const PROGRAM: &str = "pw-loopback";
/// Every node this module makes starts with it.
pub const NODE_PREFIX: &str = "openstentor.";
/// How long a source that stopped, or could not start, waits before another try.
pub const RETRY: Duration = Duration::from_secs(5);
/// Longest name shown to other software, in characters.
const LONGEST: usize = 60;

/// One source to offer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offered {
    /// `node.name`: it follows the place of the channel, never its name.
    pub node: String,
    /// `node.description`: what other software lists.
    pub name: String,
    pub source: Source,
    pub track: Track,
}

/// A source with the command line that makes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wanted {
    pub offer: Offered,
    pub arguments: Vec<String>,
}

/// `text` as a node name: lower case letters, digits, dots, dashes and underscores.
pub fn sanitise(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars().map(|c| c.to_ascii_lowercase()) {
        let c = if c.is_ascii_alphanumeric() || c == '_' || c == '.' { c } else { '-' };
        if c == '-' && (out.is_empty() || out.ends_with('-')) {
            continue;
        }
        out.push(c);
    }
    out.trim_end_matches('-').to_owned()
}

/// What other software is shown as a name: one line, no control characters, not too long.
pub fn clean(text: &str) -> String {
    let one: String = text.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    let words: Vec<&str> = one.split_whitespace().collect();
    words.join(" ").chars().take(LONGEST).collect::<String>().trim().to_owned()
}

/// Names the console in the nodes: its model, and its USB device when there are several consoles.
pub fn console_key(product_id: Option<u16>, usb_device: Option<&str>) -> String {
    let model = if is_duo(product_id) { "duo" } else { "pro-ii" };
    match usb_device.map(sanitise).filter(|d| !d.is_empty()) {
        Some(device) => format!("{model}-{device}"),
        None => model.to_owned(),
    }
}

/// Where the channel of `source` is, as the end of a node name. `None` for what is not offered.
pub fn slug(source: Source) -> Option<String> {
    Some(match source {
        Source::MainMix => "main-mix".into(),
        Source::Fader(n) => format!("fader-{n}"),
        Source::VirtualFader(n) => format!("virtual-fader-{n}"),
        Source::Combo(n) => format!("input-{n}"),
        Source::Bluetooth => "bluetooth".into(),
        Source::SmartPads => "pads".into(),
        Source::System => "computer".into(),
        Source::Chat => "chat".into(),
        Source::Usb2 => "usb-2".into(),
        Source::ChatSend | Source::Secondary | Source::Unknown(_) => return None,
    })
}

/// What a channel is called when the console gives it no name.
pub fn label(source: Source) -> String {
    match source {
        Source::MainMix => tr!("Main mix"),
        Source::Fader(n) => tr!("Fader {n}", n = n),
        Source::VirtualFader(n) => tr!("Virtual fader {n}", n = n),
        Source::Combo(n) => tr!("Input {n}", n = n),
        Source::Bluetooth => tr!("Bluetooth"),
        Source::SmartPads => tr!("Pads"),
        Source::System => tr!("Computer sound"),
        Source::Chat => tr!("Chat"),
        Source::Usb2 => tr!("USB 2"),
        Source::ChatSend | Source::Secondary | Source::Unknown(_) => String::new(),
    }
}

/// The sources to offer for `capture`.
///
/// `prefix` starts every name (`RØDECaster`), `key` is [`console_key`]. `names` is what the
/// application shows for each fader, empty when the fader carries nothing: a fader that carries
/// nothing is silence and is not offered, nor is a channel of an unknown layout.
pub fn plan(capture: &Capture, prefix: &str, key: &str, names: &HashMap<Source, String>) -> Vec<Offered> {
    if capture.kind != CaptureKind::Multitrack {
        return Vec::new();
    }
    let mut found: Vec<(Offered, String)> = Vec::new();
    for track in capture.tracks() {
        let Some(slug) = slug(track.source) else { continue };
        let given = names.get(&track.source).map(|n| clean(n)).filter(|n| !n.is_empty());
        let shown = match track.source {
            Source::Fader(_) | Source::VirtualFader(_) => match given {
                Some(name) => name,
                None => continue,
            },
            Source::MainMix => label(track.source),
            other => given.unwrap_or_else(|| label(other)),
        };
        let node = sanitise(&format!("{NODE_PREFIX}{key}.{slug}"));
        found.push((
            Offered { node, name: clean(&format!("{prefix}: {shown}")), source: track.source, track },
            label(track.source),
        ));
    }
    let shown: Vec<String> = found.iter().map(|(o, _)| o.name.clone()).collect();
    found
        .into_iter()
        .map(|(mut offer, place)| {
            if shown.iter().filter(|n| **n == offer.name).count() > 1 {
                offer.name = clean(&format!("{} ({place})", offer.name));
            }
            offer
        })
        .collect()
}

fn quoted(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars().filter(|c| !c.is_control()) {
        if c == '"' || c == '\\' {
            out.push('\\');
        }
        out.push(c);
    }
    out.push('"');
    out
}

fn position(capture: &Capture, channel: usize) -> String {
    match capture.positions.get(channel) {
        Some(p) if capture.positions.len() == capture.channels => p.clone(),
        _ => format!("AUX{channel}"),
    }
}

/// The arguments of `pw-loopback` that make `offer` from `capture`.
///
/// The capture side only asks for the channel's own ports, by name (`stream.dont-remix`), from the
/// console's node and from no other (`node.dont-fallback`). The playback side is the source.
pub fn arguments(offer: &Offered, capture: &Capture) -> Vec<String> {
    let mut from = vec![position(capture, offer.track.left)];
    from.extend(offer.track.right.map(|r| position(capture, r)));
    let (to, channels) = if offer.track.right.is_some() { ("FL FR", "2") } else { ("MONO", "1") };
    let capture_props = format!(
        "{{ node.name = {name} target.object = {target} audio.position = [ {from} ] \
         stream.dont-remix = true node.dont-fallback = true node.dont-move = true }}",
        name = quoted(&format!("{}.capture", offer.node)),
        target = quoted(&capture.node_name),
        from = from.join(" "),
    );
    let playback_props = format!(
        "{{ node.name = {name} node.description = {description} media.class = Audio/Source \
         audio.position = [ {to} ] node.virtual = true }}",
        name = quoted(&offer.node),
        description = quoted(&offer.name),
    );
    [
        "--name",
        &offer.node,
        "--channels",
        channels,
        "--channel-map",
        &format!("[ {to} ]"),
        "--capture-props",
        &capture_props,
        "--playback-props",
        &playback_props,
    ]
    .map(str::to_owned)
    .to_vec()
}

/// The program that makes the source of a software mix: it plays what it is given as a source.
pub const MIX_PROGRAM: &str = "pw-cat";

/// The node of the software mix `id`, next to those of the channels.
pub fn mix_node(key: &str, id: u16) -> String {
    sanitise(&format!("{NODE_PREFIX}{key}.mix-{id}"))
}

/// What other software lists for a software mix: `RØDECaster: Radio mix`.
pub fn mix_name(prefix: &str, name: &str) -> String {
    clean(&format!("{prefix}: {name}"))
}

/// The arguments of `pw-cat` that make `node` a source of `channels` channels at 48 kHz from the
/// 32-bit float samples written on its standard input.
pub fn mix_arguments(node: &str, name: &str, channels: usize) -> Vec<String> {
    let layout = if channels == 1 { "MONO" } else { "FL FR" };
    let props = format!(
        "{{ node.name = {node} node.description = {description} media.class = Audio/Source \
         audio.position = [ {layout} ] node.virtual = true node.dont-reconnect = true }}",
        node = quoted(node),
        description = quoted(name),
    );
    [
        "--playback",
        "--raw",
        "--rate",
        "48000",
        "--channels",
        &channels.to_string(),
        "--format",
        "f32",
        "--latency",
        "20ms",
        "-P",
        &props,
        "-",
    ]
    .map(str::to_owned)
    .to_vec()
}

/// The sources to offer for `capture`, with their command lines.
pub fn wanted(capture: &Capture, prefix: &str, key: &str, names: &HashMap<Source, String>) -> Vec<Wanted> {
    plan(capture, prefix, key, names)
        .into_iter()
        .map(|offer| Wanted { arguments: arguments(&offer, capture), offer })
        .collect()
}

/// The capture to offer: the multitrack one among those `own` accepts.
pub fn pick(captures: Vec<Capture>, own: impl Fn(&Capture) -> bool) -> Option<Capture> {
    captures.into_iter().filter(|c| c.kind == CaptureKind::Multitrack).find(|c| own(c))
}

/// How a source is doing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    Running,
    /// It stopped, or did not start; another try comes.
    Waiting,
    /// `pw-loopback` is not installed.
    NoTool,
    Failed(String),
}

/// One line of the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub node: String,
    pub name: String,
    pub state: State,
}

/// A started source.
pub trait Process: Send {
    fn alive(&mut self) -> bool;
    fn stop(&mut self);
}

/// Starts sources.
pub trait Launcher: Send {
    fn launch(&mut self, arguments: &[String]) -> io::Result<Box<dyn Process>>;
}

/// Process ids of the children that are running, shared by every console of the application.
static LIVE: Mutex<Vec<u32>> = Mutex::new(Vec::new());

fn live() -> Vec<u32> {
    LIVE.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone()
}

fn remember(pid: u32, present: bool) {
    let mut live = LIVE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    live.retain(|p| *p != pid);
    if present {
        live.push(pid);
    }
}

struct Loopback {
    child: Child,
}

impl Process for Loopback {
    fn alive(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    fn stop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        remember(self.child.id(), false);
    }
}

impl Drop for Loopback {
    fn drop(&mut self) {
        self.stop();
    }
}

/// The real `pw-loopback`.
#[derive(Default)]
pub struct System;

impl Launcher for System {
    fn launch(&mut self, arguments: &[String]) -> io::Result<Box<dyn Process>> {
        let child = Command::new(PROGRAM)
            .args(arguments)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        remember(child.id(), true);
        Ok(Box::new(Loopback { child }))
    }
}

/// A launcher whose sources never exist: the demonstration, which touches nothing.
#[derive(Default)]
pub struct Pretend;

struct Pretending;

impl Process for Pretending {
    fn alive(&mut self) -> bool {
        true
    }

    fn stop(&mut self) {}
}

impl Launcher for Pretend {
    fn launch(&mut self, _arguments: &[String]) -> io::Result<Box<dyn Process>> {
        Ok(Box::new(Pretending))
    }
}

struct Running {
    wanted: Wanted,
    process: Option<Box<dyn Process>>,
    next_try: Instant,
    failure: Option<State>,
}

impl Running {
    fn stop(&mut self) {
        if let Some(mut process) = self.process.take() {
            process.stop();
        }
    }
}

/// The sources that exist now, kept as the console and the names say.
pub struct Offering {
    launcher: Box<dyn Launcher>,
    running: Vec<Running>,
}

impl Offering {
    pub fn new(launcher: impl Launcher + 'static) -> Offering {
        Offering { launcher: Box::new(launcher), running: Vec::new() }
    }

    /// Makes the sources be `wanted`: stops those that are not, or that changed, starts the new
    /// ones and tries again those that stopped, at most once every [`RETRY`].
    pub fn sync(&mut self, wanted: Vec<Wanted>, now: Instant) -> Vec<Row> {
        let mut before = std::mem::take(&mut self.running);
        for old in &mut before {
            if !wanted.iter().any(|w| *w == old.wanted) {
                old.stop();
            }
        }
        for want in wanted {
            let kept = before.iter().position(|r| r.wanted == want);
            let entry = match kept {
                Some(i) => before.remove(i),
                None => Running { wanted: want, process: None, next_try: now, failure: None },
            };
            self.running.push(entry);
        }
        for entry in &mut self.running {
            if let Some(process) = entry.process.as_mut()
                && !process.alive()
            {
                entry.process = None;
                entry.next_try = now + RETRY;
                entry.failure = None;
            }
            if entry.process.is_none() && now >= entry.next_try {
                match self.launcher.launch(&entry.wanted.arguments) {
                    Ok(process) => {
                        entry.process = Some(process);
                        entry.failure = None;
                    }
                    Err(e) => {
                        entry.next_try = now + RETRY;
                        entry.failure = Some(if e.kind() == io::ErrorKind::NotFound {
                            State::NoTool
                        } else {
                            State::Failed(e.to_string())
                        });
                    }
                }
            }
        }
        self.rows()
    }

    /// The list as it is.
    pub fn rows(&self) -> Vec<Row> {
        self.running
            .iter()
            .map(|r| Row {
                node: r.wanted.offer.node.clone(),
                name: r.wanted.offer.name.clone(),
                state: match (&r.process, &r.failure) {
                    (Some(_), _) => State::Running,
                    (None, Some(failure)) => failure.clone(),
                    (None, None) => State::Waiting,
                },
            })
            .collect()
    }

    /// Stops every source.
    pub fn stop(&mut self) {
        for entry in &mut self.running {
            entry.stop();
        }
        self.running.clear();
    }
}

impl Drop for Offering {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Process ids of `pw-loopback` clients that own a node of ours and are not in `own`: what a
/// crashed run left behind.
pub fn leftovers(pw_dump: &str, own: &[u32]) -> Vec<u32> {
    let Ok(objects) = serde_json::from_str::<Vec<Value>>(pw_dump) else { return Vec::new() };
    let pid_of = |client: &Value| {
        let props = &client["info"]["props"];
        (props["application.process.binary"].as_str() == Some(PROGRAM))
            .then(|| props["application.process.id"].as_u64().and_then(|p| u32::try_from(p).ok()))
            .flatten()
    };
    let mut out: Vec<u32> = Vec::new();
    for node in objects.iter().filter(|o| o["type"] == "PipeWire:Interface:Node") {
        let props = &node["info"]["props"];
        if !props["node.name"].as_str().is_some_and(|n| n.starts_with(NODE_PREFIX)) {
            continue;
        }
        let Some(client) = props["client.id"].as_u64() else { continue };
        let pid = objects
            .iter()
            .find(|o| o["type"] == "PipeWire:Interface:Client" && o["id"].as_u64() == Some(client))
            .and_then(pid_of);
        if let Some(pid) = pid
            && !own.contains(&pid)
            && !out.contains(&pid)
        {
            out.push(pid);
        }
    }
    out
}

/// Stops the `pw-loopback` processes of a run that did not end well. Only a process whose name is
/// `pw-loopback` and that owns a node of ours is signalled.
pub fn sweep() {
    let Ok(output) = Command::new("pw-dump").stdin(Stdio::null()).stderr(Stdio::null()).output() else {
        return;
    };
    for pid in leftovers(&String::from_utf8_lossy(&output.stdout), &live()) {
        let name = std::fs::read_to_string(format!("/proc/{pid}/comm")).unwrap_or_default();
        if name.trim() == PROGRAM {
            let _ = Command::new("kill").arg(pid.to_string()).status();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

    use super::*;

    fn capture(product_id: u16, channels: usize) -> Capture {
        Capture {
            node_name: "alsa_input.hw_II_1".into(),
            description: "RODECaster".into(),
            kind: CaptureKind::Multitrack,
            product_id: Some(product_id),
            channels,
            positions: (0..channels).map(|c| format!("AUX{c}")).collect(),
            rate: 48_000,
            native_format: None,
            sysfs: None,
        }
    }

    fn names(list: &[(Source, &str)]) -> HashMap<Source, String> {
        list.iter().map(|(s, n)| (*s, (*n).to_owned())).collect()
    }

    fn everything() -> HashMap<Source, String> {
        let mut all = HashMap::new();
        for n in 1..=6 {
            all.insert(Source::Fader(n), format!("Mic {n}"));
        }
        for n in 1..=5 {
            all.insert(Source::VirtualFader(n), format!("Virtual {n}"));
        }
        all
    }

    #[test]
    fn a_pro_ii_in_multitrack_offers_the_main_mix_and_each_fader_that_carries_something() {
        let c = capture(0x0094, 20);
        let offered = plan(
            &c,
            "RØDECaster",
            "pro-ii",
            &names(&[(Source::Fader(1), "Alice"), (Source::Fader(3), "Bob")]),
        );
        let seen: Vec<(&str, &str, usize, Option<usize>)> =
            offered.iter().map(|o| (o.node.as_str(), o.name.as_str(), o.track.left, o.track.right)).collect();
        assert_eq!(
            seen,
            [
                ("openstentor.pro-ii.main-mix", "RØDECaster: Main mix", 0, Some(1)),
                ("openstentor.pro-ii.fader-1", "RØDECaster: Alice", 2, Some(3)),
                ("openstentor.pro-ii.fader-3", "RØDECaster: Bob", 6, Some(7)),
            ]
        );
    }

    #[test]
    fn a_pro_ii_with_every_fader_in_use_has_ten_sources_over_the_twenty_channels() {
        let offered = plan(&capture(0x0094, 20), "RØDECaster", "pro-ii", &everything());
        assert_eq!(offered.len(), 10);
        let lefts: Vec<usize> = offered.iter().map(|o| o.track.left).collect();
        assert_eq!(lefts, [0, 2, 4, 6, 8, 10, 12, 14, 16, 18]);
        assert_eq!(offered[7].node, "openstentor.pro-ii.virtual-fader-1");
        assert_eq!(offered[9].node, "openstentor.pro-ii.virtual-fader-3");
    }

    #[test]
    fn a_duo_has_four_faders_and_five_virtual_ones() {
        let offered = plan(&capture(0x0095, 20), "RØDECaster", "duo", &everything());
        let nodes: Vec<&str> = offered.iter().map(|o| o.node.as_str()).collect();
        assert_eq!(offered.len(), 10);
        assert_eq!(nodes[4], "openstentor.duo.fader-4");
        assert_eq!(nodes[5], "openstentor.duo.virtual-fader-1");
        assert_eq!(nodes[9], "openstentor.duo.virtual-fader-5");
        assert!(!nodes.contains(&"openstentor.duo.fader-5"));
        assert_eq!(offered[5].track.left, 10);
        assert_eq!(offered[9].track.left, 18);
    }

    #[test]
    fn the_stereo_modes_offer_the_main_mix_only() {
        for id in [0x0037, 0x0050] {
            let mut c = capture(id, 2);
            c.positions = vec!["FL".into(), "FR".into()];
            let offered = plan(&c, "RØDECaster", "x", &everything());
            assert_eq!(offered.len(), 1);
            assert_eq!(offered[0].source, Source::MainMix);
            let line = arguments(&offered[0], &c).join(" ");
            assert!(line.contains("audio.position = [ FL FR ]"));
        }
    }

    #[test]
    fn the_sixteen_channel_layout_has_mono_inputs() {
        let offered = plan(&capture(0x0072, 16), "RØDECaster", "pro-ii", &HashMap::new());
        assert_eq!(offered.len(), 10);
        assert_eq!(offered[1].node, "openstentor.pro-ii.input-1");
        assert_eq!(offered[1].track.right, None);
        assert_eq!(offered[1].name, "RØDECaster: Input 1");
        let line = arguments(&offered[1], &capture(0x0072, 16)).join(" ");
        assert!(line.contains("--channels 1") && line.contains("audio.position = [ AUX2 ]"));
        assert!(line.contains("audio.position = [ MONO ]"));
    }

    #[test]
    fn only_the_multitrack_capture_is_offered() {
        let mut c = capture(0x0094, 2);
        c.kind = CaptureKind::Chat;
        assert!(plan(&c, "A", "k", &everything()).is_empty());
        c.kind = CaptureKind::Secondary;
        assert!(plan(&c, "A", "k", &everything()).is_empty());
        let layout_unknown = capture(0x0073, 16);
        assert!(plan(&layout_unknown, "A", "k", &everything()).is_empty());
    }

    #[test]
    fn a_rename_changes_the_name_and_never_the_node() {
        let c = capture(0x0094, 20);
        let before = plan(&c, "RØDECaster", "pro-ii", &names(&[(Source::Fader(1), "Alice")]));
        let after = plan(&c, "RØDECaster", "pro-ii", &names(&[(Source::Fader(1), "Guest")]));
        assert_eq!(before[1].node, after[1].node);
        assert_eq!(after[1].name, "RØDECaster: Guest");
        assert_ne!(before[1], after[1]);
    }

    #[test]
    fn a_fader_that_carries_nothing_or_whose_name_is_blank_is_not_offered() {
        let c = capture(0x0094, 20);
        let offered = plan(&c, "R", "k", &names(&[(Source::Fader(1), "   "), (Source::Fader(2), "Bob")]));
        assert_eq!(offered.iter().map(|o| o.track.left).collect::<Vec<_>>(), [0, 4]);
    }

    #[test]
    fn two_faders_with_the_same_name_are_told_apart() {
        let c = capture(0x0094, 20);
        let offered = plan(&c, "R", "k", &names(&[(Source::Fader(1), "Mic"), (Source::Fader(2), "Mic")]));
        assert_eq!(offered[1].name, "R: Mic (Fader 1)");
        assert_eq!(offered[2].name, "R: Mic (Fader 2)");
        assert_ne!(offered[1].node, offered[2].node);
    }

    #[test]
    fn names_are_one_clean_line() {
        assert_eq!(clean("  Alice \n  Smith\t"), "Alice Smith");
        assert_eq!(clean(&"é".repeat(100)).chars().count(), LONGEST);
        let c = capture(0x0094, 20);
        let offered = plan(&c, "R", "k", &names(&[(Source::Fader(1), "a\u{0}b\nc")]));
        assert_eq!(offered[1].name, "R: a b c");
    }

    #[test]
    fn node_names_keep_only_safe_characters() {
        assert_eq!(sanitise("Pro II / 8-1.1"), "pro-ii-8-1.1");
        assert_eq!(sanitise("--RØDE  caster--"), "r-de-caster");
        assert_eq!(sanitise("a_b.c"), "a_b.c");
        assert_eq!(sanitise("é"), "");
        assert_eq!(console_key(Some(0x0094), None), "pro-ii");
        assert_eq!(console_key(Some(0x0095), None), "duo");
        assert_eq!(console_key(None, Some("8-1.1")), "pro-ii-8-1.1");
        assert_eq!(console_key(Some(0x0095), Some("")), "duo");
    }

    #[test]
    fn the_command_line_reads_the_channels_own_ports_and_makes_a_source() {
        let c = capture(0x0094, 20);
        let offered = plan(&c, "RØDECaster", "pro-ii", &names(&[(Source::Fader(1), "Alice \"A\"")]));
        let args = arguments(&offered[1], &c);
        assert_eq!(
            args[..6],
            ["--name", "openstentor.pro-ii.fader-1", "--channels", "2", "--channel-map", "[ FL FR ]"]
        );
        assert_eq!((args[6].as_str(), args[8].as_str()), ("--capture-props", "--playback-props"));
        assert!(args[7].contains("target.object = \"alsa_input.hw_II_1\""));
        assert!(args[7].contains("audio.position = [ AUX2 AUX3 ]"));
        assert!(args[7].contains("stream.dont-remix = true"));
        assert!(args[7].contains("node.dont-fallback = true"));
        assert!(args[9].contains("media.class = Audio/Source"));
        assert!(args[9].contains("node.name = \"openstentor.pro-ii.fader-1\""));
        assert!(args[9].contains("node.description = \"RØDECaster: Alice \\\"A\\\"\""));
        assert!(args[9].contains("audio.position = [ FL FR ]"));
        assert_eq!(args.len(), 10);
    }

    #[test]
    fn a_node_without_listed_positions_is_read_by_the_aux_number() {
        let mut c = capture(0x0094, 20);
        c.positions.clear();
        let offered = plan(&c, "R", "k", &names(&[(Source::Fader(6), "F")]));
        let line = arguments(&offered[1], &c).join(" ");
        assert!(line.contains("audio.position = [ AUX12 AUX13 ]"));
    }

    #[test]
    fn the_console_is_picked_among_the_captures() {
        let mut other = capture(0x0095, 20);
        other.sysfs = Some("/other".into());
        let mut mine = capture(0x0094, 20);
        mine.sysfs = Some("/mine".into());
        let mut chat = capture(0x0094, 2);
        chat.kind = CaptureKind::Chat;
        let found =
            pick(vec![chat.clone(), other.clone(), mine.clone()], |c| c.sysfs.as_deref() == Some("/mine"));
        assert_eq!(found, Some(mine));
        assert_eq!(pick(vec![chat], |_| true), None);
        assert_eq!(pick(vec![other], |_| false), None);
    }

    struct Counting {
        launched: Arc<AtomicUsize>,
        stopped: Arc<AtomicUsize>,
        fail: Option<io::ErrorKind>,
        dies: Arc<AtomicBool>,
    }

    struct Fake {
        stopped: Arc<AtomicUsize>,
        dies: Arc<AtomicBool>,
    }

    impl Process for Fake {
        fn alive(&mut self) -> bool {
            !self.dies.load(Ordering::SeqCst)
        }

        fn stop(&mut self) {
            self.stopped.fetch_add(1, Ordering::SeqCst);
        }
    }

    impl Launcher for Counting {
        fn launch(&mut self, _: &[String]) -> io::Result<Box<dyn Process>> {
            if let Some(kind) = self.fail {
                return Err(io::Error::new(kind, "no"));
            }
            self.launched.fetch_add(1, Ordering::SeqCst);
            Ok(Box::new(Fake { stopped: self.stopped.clone(), dies: self.dies.clone() }))
        }
    }

    struct Bench {
        offering: Offering,
        launched: Arc<AtomicUsize>,
        stopped: Arc<AtomicUsize>,
        dies: Arc<AtomicBool>,
    }

    fn bench(fail: Option<io::ErrorKind>) -> Bench {
        let (launched, stopped, dies) = (Arc::default(), Arc::default(), Arc::default());
        let launcher = Counting {
            launched: Arc::clone(&launched),
            stopped: Arc::clone(&stopped),
            fail,
            dies: Arc::clone(&dies),
        };
        Bench { offering: Offering::new(launcher), launched, stopped, dies }
    }

    fn want(c: &Capture, who: &[(Source, &str)]) -> Vec<Wanted> {
        wanted(c, "R", "k", &names(who))
    }

    #[test]
    fn sources_start_once_and_are_left_alone() {
        let mut b = bench(None);
        let c = capture(0x0094, 20);
        let now = Instant::now();
        let rows = b.offering.sync(want(&c, &[(Source::Fader(1), "Alice")]), now);
        assert_eq!(rows.len(), 2);
        assert!(rows.iter().all(|r| r.state == State::Running));
        b.offering.sync(want(&c, &[(Source::Fader(1), "Alice")]), now + Duration::from_secs(3));
        assert_eq!(b.launched.load(Ordering::SeqCst), 2);
        assert_eq!(b.stopped.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn a_rename_restarts_only_that_source_and_a_removed_fader_stops() {
        let mut b = bench(None);
        let c = capture(0x0094, 20);
        let now = Instant::now();
        b.offering.sync(want(&c, &[(Source::Fader(1), "Alice"), (Source::Fader(2), "Bob")]), now);
        assert_eq!(b.launched.load(Ordering::SeqCst), 3);
        b.offering.sync(want(&c, &[(Source::Fader(1), "Guest"), (Source::Fader(2), "Bob")]), now);
        assert_eq!((b.launched.load(Ordering::SeqCst), b.stopped.load(Ordering::SeqCst)), (4, 1));
        let rows = b.offering.sync(want(&c, &[(Source::Fader(1), "Guest")]), now);
        assert_eq!(rows.len(), 2);
        assert_eq!(b.stopped.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn nothing_wanted_stops_everything_and_dropping_does_too() {
        let mut b = bench(None);
        let c = capture(0x0094, 20);
        b.offering.sync(want(&c, &[(Source::Fader(1), "Alice")]), Instant::now());
        let rows = b.offering.sync(Vec::new(), Instant::now());
        assert!(rows.is_empty());
        assert_eq!(b.stopped.load(Ordering::SeqCst), 2);
        let mut again = bench(None);
        again.offering.sync(want(&c, &[(Source::Fader(1), "Alice")]), Instant::now());
        let stopped = Arc::clone(&again.stopped);
        drop(again.offering);
        assert_eq!(stopped.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn a_source_that_stopped_comes_back_after_the_pause() {
        let mut b = bench(None);
        let c = capture(0x0094, 20);
        let now = Instant::now();
        b.offering.sync(want(&c, &[]), now);
        b.dies.store(true, Ordering::SeqCst);
        let rows = b.offering.sync(want(&c, &[]), now + Duration::from_secs(1));
        assert_eq!(rows[0].state, State::Waiting);
        b.dies.store(false, Ordering::SeqCst);
        assert_eq!(b.offering.sync(want(&c, &[]), now + Duration::from_secs(2))[0].state, State::Waiting);
        let rows = b.offering.sync(want(&c, &[]), now + Duration::from_secs(7));
        assert_eq!(rows[0].state, State::Running);
        assert_eq!(b.launched.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn a_missing_pw_loopback_is_said_and_tried_again_later() {
        let mut b = bench(Some(io::ErrorKind::NotFound));
        let c = capture(0x0094, 20);
        let rows = b.offering.sync(want(&c, &[]), Instant::now());
        assert_eq!(rows[0].state, State::NoTool);
        let mut other = bench(Some(io::ErrorKind::PermissionDenied));
        let rows = other.offering.sync(want(&c, &[]), Instant::now());
        assert!(matches!(&rows[0].state, State::Failed(why) if why == "no"));
    }

    #[test]
    fn a_software_mix_is_offered_by_a_name_that_follows_its_number_and_not_its_name() {
        assert_eq!(mix_node("pro-ii", 3), "openstentor.pro-ii.mix-3");
        assert_eq!(mix_name("RØDECaster", "  Radio\nmix "), "RØDECaster: Radio mix");
        let stereo = mix_arguments("openstentor.pro-ii.mix-3", "RØDECaster: \"Radio\"", 2);
        assert!(stereo.contains(&"--playback".to_owned()) && stereo.last().is_some_and(|l| l == "-"));
        let props = &stereo[stereo.len() - 2];
        assert!(props.contains("media.class = Audio/Source"));
        assert!(props.contains("audio.position = [ FL FR ]"));
        assert!(props.contains("node.description = \"RØDECaster: \\\"Radio\\\"\""));
        assert!(mix_arguments("n", "d", 1)[mix_arguments("n", "d", 1).len() - 2].contains("[ MONO ]"));
    }

    #[test]
    fn leftovers_are_the_loopbacks_of_other_runs_that_own_a_node_of_ours() {
        let dump = serde_json::json!([
            {"id": 10, "type": "PipeWire:Interface:Client", "info": {"props": {
                "application.process.id": 4001, "application.process.binary": "pw-loopback"}}},
            {"id": 11, "type": "PipeWire:Interface:Client", "info": {"props": {
                "application.process.id": 4002, "application.process.binary": "pw-loopback"}}},
            {"id": 12, "type": "PipeWire:Interface:Client", "info": {"props": {
                "application.process.id": 4003, "application.process.binary": "obs"}}},
            {"id": 20, "type": "PipeWire:Interface:Node", "info": {"props": {
                "node.name": "openstentor.pro-ii.fader-1", "client.id": 10}}},
            {"id": 21, "type": "PipeWire:Interface:Node", "info": {"props": {
                "node.name": "openstentor.pro-ii.fader-1.capture", "client.id": 10}}},
            {"id": 22, "type": "PipeWire:Interface:Node", "info": {"props": {
                "node.name": "openstentor.pro-ii.fader-2", "client.id": 11}}},
            {"id": 23, "type": "PipeWire:Interface:Node", "info": {"props": {
                "node.name": "openstentor.x", "client.id": 12}}},
            {"id": 24, "type": "PipeWire:Interface:Node", "info": {"props": {
                "node.name": "alsa_input.other", "client.id": 10}}}
        ])
        .to_string();
        assert_eq!(leftovers(&dump, &[]), [4001, 4002]);
        assert_eq!(leftovers(&dump, &[4001]), [4002]);
        assert!(leftovers("not json", &[]).is_empty());
    }
}
