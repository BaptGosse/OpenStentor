//! Playing sound into a channel of the console: the sound of the intercom goes to a USB playback
//! channel of the console, which has its own fader there.

use std::io::{self, Write};
use std::process::{Child, Command, Stdio};

use openstentor_computer::{Controller, Graph, PlaybackChannel};
use openstentor_device::transfer::find_program;
use openstentor_i18n::tr;

/// Takes interleaved stereo samples at 48 kHz.
pub trait Player: Send {
    fn write(&mut self, samples: &[f32]) -> io::Result<()>;
}

/// The node name of a playback channel of the console, from the output of `pw-dump`.
pub fn node_of(dump: &str, channel: PlaybackChannel) -> Result<String, String> {
    let graph = Graph::from_dump(dump).map_err(|_| tr!("PipeWire does not answer"))?;
    Controller::playback_node(&graph, channel).map(|node| node.name.clone()).map_err(|e| e.to_string())
}

/// `pw-cat` as a command that plays raw float samples from its standard input on the node
/// `target` only: it never falls back to another output, nor is moved.
pub fn command(program: &std::path::Path, target: &str) -> Command {
    let mut command = Command::new(program);
    command.args([
        "--playback",
        "--raw",
        "--rate",
        "48000",
        "--channels",
        "2",
        "--format",
        "f32",
        "--target",
        target,
        "--latency",
        "960",
        "-P",
        "{ application.name = \"OpenStentor\" node.name = \"openstentor-intercom\" media.name = \"Intercom\" \
         node.dont-fallback = true node.dont-move = true node.dont-reconnect = true }",
        "-",
    ]);
    command
}

struct PipeWire(Child);

impl Player for PipeWire {
    fn write(&mut self, samples: &[f32]) -> io::Result<()> {
        let stdin = self.0.stdin.as_mut().ok_or_else(|| io::Error::other("closed"))?;
        let bytes: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
        stdin.write_all(&bytes)
    }
}

impl Drop for PipeWire {
    fn drop(&mut self) {
        drop(self.0.stdin.take());
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Opens the playback of `channel`. Only PipeWire is handled; the other systems say so.
pub fn open(channel: PlaybackChannel) -> Result<Box<dyn Player>, String> {
    if !cfg!(all(unix, not(target_os = "macos"))) {
        return Err(tr!("Playing the intercom into the console is not available on this system yet"));
    }
    let program = find_program("pw-cat")
        .or_else(|| find_program("pw-play"))
        .ok_or_else(|| tr!("{tool} is not installed", tool = "pw-cat"))?;
    let dump = Command::new("pw-dump")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .map_err(|_| tr!("{tool} is not installed", tool = "pw-dump"))?;
    let target = node_of(&String::from_utf8_lossy(&dump.stdout), channel)?;
    let child = command(&program, &target)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| tr!("Cannot start {program}: {error}", program = "pw-cat", error = "no"))?;
    Ok(Box::new(PipeWire(child)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_player_is_pinned_to_its_target() {
        let c = command(std::path::Path::new("/usr/bin/pw-cat"), "alsa_output.usb-RODE.Line14");
        let args: Vec<String> = c.get_args().map(|a| a.to_string_lossy().into_owned()).collect();
        let at = args.iter().position(|a| a == "--target").expect("target");
        assert_eq!(args[at + 1], "alsa_output.usb-RODE.Line14");
        let props = args.iter().find(|a| a.contains("node.dont-fallback")).expect("props");
        assert!(props.contains("node.dont-move = true") && props.contains("node.dont-reconnect = true"));
        assert_eq!(args.last().map(String::as_str), Some("-"));
    }
}
