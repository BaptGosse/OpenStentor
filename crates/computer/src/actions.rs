//! Changing the audio graph: moving streams, volume, mute and card profiles.
//!
//! Moves write `target.object` (and the older `target.node`) in the `default` metadata, which the
//! session manager honours the way volume controls do. Nothing here restarts or reconfigures
//! PipeWire.

use openstentor_i18n::tr;
use std::sync::Arc;

use crate::apps::{Direction, PinReason, Stream};
use crate::console::{CaptureChannel, ChannelRef, Console, PlaybackChannel};
use crate::error::Error;
use crate::graph::{Graph, Node, NodeId};
use crate::tools::{Runner, SystemRunner, Tool, Tools};

/// Highest value of the perceptual volume scale we set (150 %).
pub const MAX_VOLUME: f32 = 1.5;

/// Result of a move.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MoveOutcome {
    /// The stream refuses moves; the request was still sent but is likely to be ignored.
    pub pinned: Option<PinReason>,
}

/// Sends changes to PipeWire through its tools.
#[derive(Clone)]
pub struct Controller {
    tools: Tools,
    runner: Arc<dyn Runner>,
}

impl Controller {
    pub fn new(tools: Tools) -> Controller {
        Controller { tools, runner: Arc::new(SystemRunner::default()) }
    }

    pub fn with_runner(tools: Tools, runner: Arc<dyn Runner>) -> Controller {
        Controller { tools, runner }
    }

    fn run(&self, tool: Tool, args: &[&str]) -> Result<(), Error> {
        self.tools.run(self.runner.as_ref(), tool, args).map(|_| ())
    }

    /// Node of a console playback channel.
    pub fn playback_node<'g>(graph: &'g Graph, channel: PlaybackChannel) -> Result<&'g Node, Error> {
        let console = Console::detect(graph).ok_or_else(|| Error::ChannelUnavailable {
            channel: channel.display_name().to_owned(),
            hint: tr!("PipeWire does not see the console."),
        })?;
        let channel_node = console.playback_node(channel).ok_or_else(|| Error::ChannelUnavailable {
            channel: channel.display_name().to_owned(),
            hint: if console.card.mode.supports_channel_routing() {
                tr!("Check the card profile.")
            } else {
                tr!("The console is not in dynamic multitrack mode; see the diagnosis.")
            },
        })?;
        graph.node(channel_node.node_id).ok_or_else(|| Error::NotFound(channel.display_name().to_owned()))
    }

    /// Node of a console capture channel.
    pub fn capture_node<'g>(graph: &'g Graph, channel: CaptureChannel) -> Result<&'g Node, Error> {
        let console = Console::detect(graph).ok_or_else(|| Error::ChannelUnavailable {
            channel: channel.display_name(),
            hint: tr!("PipeWire does not see the console."),
        })?;
        let channel_node = console.capture_node(channel).ok_or_else(|| Error::ChannelUnavailable {
            channel: channel.display_name(),
            hint: tr!("Check the card profile and the console's USB mode."),
        })?;
        graph.node(channel_node.node_id).ok_or_else(|| Error::NotFound(channel.display_name()))
    }

    /// Moves a playback stream to a console channel.
    pub fn move_to_channel(
        &self,
        graph: &Graph,
        stream: &Stream,
        channel: PlaybackChannel,
    ) -> Result<MoveOutcome, Error> {
        let target = Controller::playback_node(graph, channel)?;
        self.move_stream(graph, stream, target.id)
    }

    /// Moves a capture stream to a console capture channel.
    pub fn move_capture_to_channel(
        &self,
        graph: &Graph,
        stream: &Stream,
        channel: CaptureChannel,
    ) -> Result<MoveOutcome, Error> {
        let target = Controller::capture_node(graph, channel)?;
        self.move_stream(graph, stream, target.id)
    }

    /// Moves a stream to a sink (playback) or a source (capture) node.
    pub fn move_stream(&self, graph: &Graph, stream: &Stream, target: NodeId) -> Result<MoveOutcome, Error> {
        let stream_node = graph.node(stream.node_id).ok_or_else(|| Error::NotFound(tr!("the stream")))?;
        if stream_node.serial != Some(stream.serial) {
            return Err(Error::NotFound(tr!("the stream")));
        }
        let target_node = graph.node(target).ok_or_else(|| Error::NotFound(tr!("the target device")))?;
        let compatible = match stream.direction {
            Direction::Playback => target_node.is_sink(),
            Direction::Capture => target_node.is_source(),
        };
        if !compatible {
            return Err(Error::Invalid(if stream.direction == Direction::Playback {
                tr!(
                    "\"{label}\" cannot receive this stream: a playback stream needs a sink.",
                    label = target_node.label()
                )
            } else {
                tr!(
                    "\"{label}\" cannot receive this stream: a capture stream needs a source.",
                    label = target_node.label()
                )
            }));
        }
        let serial = target_node.serial.ok_or_else(|| Error::NotFound(target_node.label().to_owned()))?;
        let id = stream.node_id.to_string();
        self.run(Tool::PwMetadata, &[&id, "target.object", &serial.to_string(), "Spa:Id"])?;
        self.run(Tool::PwMetadata, &[&id, "target.node", &target.to_string(), "Spa:Id"])?;
        Ok(MoveOutcome { pinned: stream.pin.clone() })
    }

    /// Removes our target so that the session manager picks the device again.
    pub fn reset_stream(&self, stream: &Stream) -> Result<(), Error> {
        let id = stream.node_id.to_string();
        self.run(Tool::PwMetadata, &["-d", &id, "target.object"])?;
        self.run(Tool::PwMetadata, &["-d", &id, "target.node"])
    }

    /// Sets a stream's volume on the scale volume controls show (1.0 is 100 %).
    pub fn set_stream_volume(&self, stream: &Stream, perceptual: f32) -> Result<(), Error> {
        if !perceptual.is_finite() {
            return Err(Error::Invalid(tr!("the volume is not a number")));
        }
        let value = perceptual.clamp(0.0, MAX_VOLUME);
        self.run(Tool::Wpctl, &["set-volume", &stream.node_id.to_string(), &format!("{value:.3}")])
    }

    pub fn set_stream_mute(&self, stream: &Stream, mute: bool) -> Result<(), Error> {
        self.run(Tool::Wpctl, &["set-mute", &stream.node_id.to_string(), if mute { "1" } else { "0" }])
    }

    /// Selects a card profile, for example `HiFi` on the console card.
    pub fn set_card_profile(&self, device_id: u32, profile_index: u32) -> Result<(), Error> {
        self.run(Tool::Wpctl, &["set-profile", &device_id.to_string(), &profile_index.to_string()])
    }
}

/// Channel a stream currently plays to, when it is one of the console's.
pub fn current_channel(stream: &Stream) -> Option<ChannelRef> {
    match &stream.destination {
        crate::apps::Destination::Console(c) => Some(*c),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apps::Overview;
    use crate::tools::RecordingRunner;

    fn dynamic() -> Graph {
        let text = include_str!("../tests/fixtures/dynamic.json");
        Graph::from_dump(text).unwrap()
    }

    fn controller() -> (Controller, Arc<RecordingRunner>) {
        let runner = Arc::new(RecordingRunner::new());
        (Controller::with_runner(Tools::for_tests(), runner.clone()), runner)
    }

    #[test]
    fn move_writes_serial_and_node_id() {
        let graph = dynamic();
        let overview = Overview::from_graph(&graph);
        let app = overview.applications.iter().find(|a| a.display_name == "spotify").unwrap();
        let stream = &app.playback[0];
        let (controller, runner) = controller();
        let outcome = controller.move_to_channel(&graph, stream, PlaybackChannel::Music).unwrap();
        assert_eq!(outcome.pinned, None);
        let music = Controller::playback_node(&graph, PlaybackChannel::Music).unwrap();
        let lines = runner.lines();
        assert_eq!(
            lines[0],
            format!("pw-metadata {} target.object {} Spa:Id", stream.node_id, music.serial.unwrap())
        );
        assert_eq!(lines[1], format!("pw-metadata {} target.node {} Spa:Id", stream.node_id, music.id));
    }

    #[test]
    fn pinned_streams_are_reported() {
        let graph = dynamic();
        let overview = Overview::from_graph(&graph);
        let app = overview.applications.iter().find(|a| a.display_name == "Pinned Recorder").unwrap();
        let (controller, _) = controller();
        let outcome = controller.move_to_channel(&graph, &app.playback[0], PlaybackChannel::Game).unwrap();
        assert_eq!(outcome.pinned, Some(PinReason::DontMove));
    }

    #[test]
    fn capture_stream_cannot_go_to_a_sink() {
        let graph = dynamic();
        let overview = Overview::from_graph(&graph);
        let app = overview.applications.iter().find(|a| a.display_name == "Discord").unwrap();
        let sink = Controller::playback_node(&graph, PlaybackChannel::Chat).unwrap().id;
        let (controller, runner) = controller();
        let err = controller.move_stream(&graph, &app.capture[0], sink).unwrap_err();
        assert!(matches!(err, Error::Invalid(_)));
        assert!(runner.lines().is_empty());
    }

    #[test]
    fn missing_channel_in_basic_mode_explains() {
        let graph = Graph::from_dump(include_str!("../tests/fixtures/basic.json")).unwrap();
        let err = Controller::playback_node(&graph, PlaybackChannel::Game).unwrap_err();
        assert!(matches!(err, Error::ChannelUnavailable { .. }));
        assert!(err.to_string().contains("dynamic multitrack"));
    }

    #[test]
    fn reset_volume_mute_and_profile_commands() {
        let graph = dynamic();
        let overview = Overview::from_graph(&graph);
        let stream = &overview.applications.iter().find(|a| a.display_name == "spotify").unwrap().playback[0];
        let (controller, runner) = controller();
        controller.reset_stream(stream).unwrap();
        controller.set_stream_volume(stream, 9.0).unwrap();
        controller.set_stream_mute(stream, true).unwrap();
        controller.set_card_profile(107, 1).unwrap();
        assert!(controller.set_stream_volume(stream, f32::NAN).is_err());
        let id = stream.node_id;
        assert_eq!(
            runner.lines(),
            [
                format!("pw-metadata -d {id} target.object"),
                format!("pw-metadata -d {id} target.node"),
                format!("wpctl set-volume {id} 1.500"),
                format!("wpctl set-mute {id} 1"),
                "wpctl set-profile 107 1".to_owned(),
            ]
        );
    }
}
