//! Playing sound into a channel of the console: the sound of the intercom goes to a USB playback
//! channel of the console, which has its own fader there.

use std::collections::VecDeque;
use std::io;
use std::process::Command;
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
use std::{
    io::Write,
    process::{Child, Stdio},
};

use openstentor_computer::{Controller, Graph, PlaybackChannel};
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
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

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
struct PipeWire(Child);

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
impl Player for PipeWire {
    fn write(&mut self, samples: &[f32]) -> io::Result<()> {
        let stdin = self.0.stdin.as_mut().ok_or_else(|| io::Error::other("closed"))?;
        let bytes: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
        stdin.write_all(&bytes)
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
impl Drop for PipeWire {
    fn drop(&mut self) {
        drop(self.0.stdin.take());
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Sound waiting for the sound card: half a second of stereo at most.
pub const BACKLOG: usize = 48_000;

/// Adds interleaved stereo samples to `queue`, dropping the oldest ones past [`BACKLOG`].
pub fn queue_samples(queue: &mut VecDeque<f32>, samples: &[f32]) {
    queue.extend(samples.iter().copied());
    let extra = queue.len().saturating_sub(BACKLOG);
    queue.drain(..extra);
}

/// Fills `out`, frames of `channels`, from the stereo samples of `queue`: left and right on the
/// first two channels (a mix of both on a mono device), the others and any shortage in silence.
pub fn fill_frames(queue: &mut VecDeque<f32>, out: &mut [f32], channels: usize) {
    let channels = channels.max(1);
    for frame in out.chunks_mut(channels) {
        frame.fill(0.0);
        if queue.len() < 2 {
            continue;
        }
        let left = queue.pop_front().unwrap_or(0.0);
        let right = queue.pop_front().unwrap_or(0.0);
        match frame {
            [only] => *only = (left + right) / 2.0,
            [first, second, ..] => {
                *first = left;
                *second = right;
            }
            [] => {}
        }
    }
}

fn plain(name: &str) -> String {
    name.to_lowercase().replace('ø', "o")
}

/// Which of the sound outputs `names` is the channel `channel` of a console: a name that says
/// RODECaster and the channel's name. When none does, the error lists the outputs of the console.
pub fn output_for(names: &[String], channel: PlaybackChannel) -> Result<usize, String> {
    let ours: Vec<(usize, &String)> =
        names.iter().enumerate().filter(|(_, n)| plain(n).contains("rodecaster")).collect();
    if ours.is_empty() {
        return Err(tr!("The console's sound is not there"));
    }
    let wanted = plain(channel.display_name());
    if let Some((i, _)) = ours.iter().find(|(_, n)| plain(n).contains(&wanted)) {
        return Ok(*i);
    }
    let list = ours.iter().map(|(_, n)| n.as_str()).collect::<Vec<_>>().join(", ");
    Err(tr!(
        "No sound output of the console is named {channel}. Outputs of the console on this computer: {list}",
        channel = channel.display_name(),
        list = list
    ))
}

/// Opens the playback of `channel`. The demo never plays into a real console.
pub fn open(channel: PlaybackChannel) -> Result<Box<dyn Player>, String> {
    open_for(channel, crate::paths::is_demo())
}

fn open_for(channel: PlaybackChannel, demo: bool) -> Result<Box<dyn Player>, String> {
    if demo { Err(tr!("Not in the demo: it would play into a real console")) } else { open_real(channel) }
}

/// Opens the playback of `channel`: `pw-cat` on the node of the channel.
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn open_real(channel: PlaybackChannel) -> Result<Box<dyn Player>, String> {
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

/// Opens the playback of `channel`: the output device of the sound system whose name says so.
#[cfg(any(target_os = "macos", target_os = "windows"))]
fn open_real(channel: PlaybackChannel) -> Result<Box<dyn Player>, String> {
    crate::platform::open_player(channel)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_demo_never_plays_into_a_console() {
        let refused = open_for(PlaybackChannel::Chat, true).err().expect("refused");
        assert!(refused.contains("demo"), "{refused}");
    }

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

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn a_channel_is_the_output_that_carries_its_name() {
        let outputs = names(&[
            "Speakers (Realtek)",
            "System (RØDECaster Pro II)",
            "Chat (RØDECaster Pro II)",
            "Virtual A (RØDECaster Pro II)",
            "Virtual B (RØDECaster Pro II)",
        ]);
        assert_eq!(output_for(&outputs, PlaybackChannel::Chat), Ok(2));
        assert_eq!(output_for(&outputs, PlaybackChannel::VirtualB), Ok(4));
        assert_eq!(output_for(&outputs, PlaybackChannel::System), Ok(1));
    }

    #[test]
    fn without_a_matching_name_the_outputs_of_the_console_are_listed() {
        let outputs = names(&["Speakers", "RODECaster Pro II Stereo"]);
        let error = output_for(&outputs, PlaybackChannel::Music).expect_err("no match");
        assert!(error.contains("RODECaster Pro II Stereo") && !error.contains("Speakers"));
        assert!(output_for(&names(&["Speakers"]), PlaybackChannel::Music).is_err());
    }

    #[test]
    fn the_queue_keeps_the_latest_half_second() {
        let mut queue = VecDeque::new();
        queue_samples(&mut queue, &[0.0; BACKLOG]);
        queue_samples(&mut queue, &[1.0, 2.0]);
        assert_eq!(queue.len(), BACKLOG);
        assert_eq!(queue.back(), Some(&2.0));
    }

    #[test]
    fn frames_are_filled_for_any_number_of_channels() {
        let mut queue: VecDeque<f32> = [0.1, 0.2, 0.3, 0.4].into();
        let mut out = [9.0; 8];
        fill_frames(&mut queue, &mut out, 4);
        assert_eq!(out, [0.1, 0.2, 0.0, 0.0, 0.3, 0.4, 0.0, 0.0]);
        let mut queue: VecDeque<f32> = [0.2, 0.4].into();
        let mut out = [9.0; 3];
        fill_frames(&mut queue, &mut out, 1);
        assert_eq!(out[0], 0.3);
        assert_eq!(out[1..], [0.0, 0.0]);
    }
}
