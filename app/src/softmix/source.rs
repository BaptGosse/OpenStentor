//! A mix as a source of sound: the console's channels in, the mix out, as the outputs read it.

use std::sync::Arc;
use std::time::Duration;

use openstentor_i18n::tr;

use super::dsp::{Lane, Renderer, strip_gains};
use super::model::{Fx, gain};
use super::registry::{Live, shared};
use crate::capture::{AudioSource, Feed};
use crate::lan::bus::{self, ChannelSet, Step, Tap};
use crate::meters::{self, Capture, CaptureKind, Source};

/// How much of a peak is left after one block, for the meters.
const FALL: f32 = 0.95;

/// Mixes what a [`Tap`] gives and writes the mix as 32-bit float frames. A change of the mix is
/// followed at the next block; a mix that becomes mono or stereo, or that is deleted, ends the
/// source.
pub struct MixSource {
    tap: Tap,
    live: Arc<Live>,
    lanes: Vec<(Source, Lane)>,
    renderer: Renderer,
    targets: Vec<(f32, f32)>,
    seen: u64,
    stereo: bool,
    duplicate: bool,
    sources: Vec<Source>,
    scratch: Vec<f32>,
}

impl MixSource {
    /// `lanes` say where each channel of the mix is in the frames of `tap`. `duplicate` writes a
    /// mono mix on two channels, for what only takes stereo.
    pub fn new(tap: Tap, live: Arc<Live>, lanes: Vec<(Source, Lane)>, duplicate: bool) -> MixSource {
        let mix = live.mix();
        let renderer =
            Renderer::new(lanes.iter().map(|(_, l)| *l).collect(), tap.width(), mix.stereo, mix.limiter);
        let sources = lanes.iter().map(|(s, _)| *s).collect();
        MixSource {
            tap,
            live,
            lanes,
            renderer,
            targets: Vec::new(),
            seen: 0,
            stereo: mix.stereo,
            duplicate,
            sources,
            scratch: Vec::new(),
        }
    }

    /// Channels in each frame that this source writes.
    pub fn width(&self) -> usize {
        if self.stereo || self.duplicate { 2 } else { 1 }
    }

    fn follow(&mut self) -> bool {
        let version = self.live.version();
        if version == self.seen {
            return true;
        }
        let mix = self.live.mix();
        if mix.stereo != self.stereo {
            return false;
        }
        self.renderer.set_limiter(mix.limiter);
        self.renderer.set_master(gain(mix.master_db));
        self.renderer.set_delay(mix.delay_ms);
        let fx: Vec<Fx> = self
            .lanes
            .iter()
            .map(|(source, _)| {
                mix.strips.iter().find(|s| s.source == *source).map_or(Fx::default(), |s| s.fx)
            })
            .collect();
        self.renderer.set_fx(&fx);
        let around: Vec<bool> = self
            .lanes
            .iter()
            .map(|(source, _)| mix.strips.iter().any(|s| s.source == *source && s.around))
            .collect();
        self.renderer.set_around(&around, self.seen == 0);
        self.renderer.set_chain(&mix.chain);
        self.targets = self
            .lanes
            .iter()
            .map(|(source, lane)| {
                mix.strips
                    .iter()
                    .find(|s| s.source == *source)
                    .map_or((0.0, 0.0), |s| strip_gains(s, lane.stereo, mix.stereo))
            })
            .collect();
        self.seen = version;
        true
    }
}

impl AudioSource for MixSource {
    fn next(&mut self, wait: Duration) -> Feed {
        if self.live.gone() || !self.follow() {
            return Feed::End;
        }
        match self.tap.next(wait) {
            Step::Idle => Feed::Idle,
            Step::End => Feed::End,
            Step::Audio(samples) => {
                self.scratch.clear();
                self.renderer.render(&samples, &self.targets, &mut self.scratch);
                let (peaks, out) = self.renderer.take_peaks();
                self.live.meters.push(&self.sources, &peaks, out, FALL);
                self.live.meters.push_work(&self.renderer.take_work(), FALL);
                let twice = self.duplicate && !self.stereo;
                let mut bytes = Vec::with_capacity(self.scratch.len() * if twice { 8 } else { 4 });
                for sample in &self.scratch {
                    bytes.extend_from_slice(&sample.to_le_bytes());
                    if twice {
                        bytes.extend_from_slice(&sample.to_le_bytes());
                    }
                }
                Feed::Data(bytes)
            }
        }
    }
}

/// The multitrack capture that has the most channels of the mix.
fn pick<'a>(captures: &'a [Capture], sources: &[Source]) -> Option<&'a Capture> {
    captures
        .iter()
        .filter(|c| c.kind == CaptureKind::Multitrack)
        .map(|c| (sources.iter().filter(|s| c.tracks().iter().any(|t| t.source == **s)).count(), c))
        .filter(|(n, _)| *n > 0)
        .max_by_key(|(n, _)| *n)
        .map(|(_, c)| c)
}

/// The channels of the mix that `capture` has, with where each one is in the frames taken from it.
pub fn plan(capture: &Capture, sources: &[Source]) -> (ChannelSet, Vec<(Source, Lane)>) {
    let tracks = capture.tracks();
    let mut kept = Vec::new();
    let mut lanes = Vec::new();
    let mut offset = 0;
    for source in sources {
        let Some(track) = tracks.iter().find(|t| t.source == *source) else { continue };
        kept.push(*source);
        lanes.push((*source, Lane { offset, stereo: track.right.is_some() }));
        offset += 1 + usize::from(track.right.is_some());
    }
    (ChannelSet(kept), lanes)
}

fn build(live: &Arc<Live>, duplicate: bool) -> Result<MixSource, String> {
    let mix = live.mix();
    let wanted: Vec<Source> = mix.strips.iter().map(|s| s.source).collect();
    let captures = meters::find_captures().map_err(|_| crate::capture::cannot_read())?;
    let capture = pick(&captures, &wanted).ok_or_else(|| tr!("The console's sound is not there"))?;
    let (set, lanes) = plan(capture, &wanted);
    let (capture, take) = bus::locate(std::slice::from_ref(capture), &set)?;
    let width = take.len();
    let source = crate::capture::open_shared(&capture, bus::capture_command, true)?;
    let tap = Tap::new(source, capture.channels, take);
    debug_assert_eq!(tap.width(), width);
    Ok(MixSource::new(tap, live.clone(), lanes, duplicate))
}

/// The sound of the mix `id`, to give to the bus: a tap of the mix itself.
pub fn open(id: u16) -> Result<Tap, String> {
    let live = shared().get(id).ok_or_else(|| tr!("This mix does not exist any more"))?;
    let source = build(&live, false)?;
    let width = source.width();
    Ok(Tap::new(Box::new(source), width, (0..width).collect()))
}

/// The sound of the mix `id` as stereo at 48 kHz, for radio streaming.
pub fn stereo_input(id: u16) -> Result<Box<dyn AudioSource>, String> {
    let live = shared().get(id).ok_or_else(|| tr!("This mix does not exist any more"))?;
    Ok(Box::new(build(&live, true)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::softmix::registry::Registry;

    struct Blocks(Vec<Vec<u8>>);

    impl AudioSource for Blocks {
        fn next(&mut self, _wait: Duration) -> Feed {
            if self.0.is_empty() { Feed::Idle } else { Feed::Data(self.0.remove(0)) }
        }
    }

    fn frames(count: usize, left: f32, right: f32) -> Vec<u8> {
        (0..count).flat_map(|_| [left, right]).flat_map(f32::to_le_bytes).collect()
    }

    fn floats(bytes: &[u8]) -> Vec<f32> {
        bytes.as_chunks::<4>().0.iter().map(|b| f32::from_le_bytes(*b)).collect()
    }

    fn source(blocks: Vec<Vec<u8>>, registry: &Registry, id: u16, duplicate: bool) -> MixSource {
        let live = registry.get(id).expect("live");
        let tap = Tap::new(Box::new(Blocks(blocks)), 2, vec![0, 1]);
        MixSource::new(tap, live, vec![(Source::Fader(1), Lane { offset: 0, stereo: true })], duplicate)
    }

    fn registry() -> (Registry, u16) {
        let registry = Registry::new();
        let id = registry.create("Radio", &[Source::Fader(1)]).expect("made");
        registry.edit(id, |m| m.limiter = false).expect("edited");
        (registry, id)
    }

    fn last_pair(feed: Feed) -> (f32, f32) {
        let Feed::Data(bytes) = feed else { panic!("data") };
        let v = floats(&bytes);
        (v[v.len() - 2], v[v.len() - 1])
    }

    #[test]
    fn a_mix_gives_the_sound_of_its_channels_and_follows_a_change_while_it_runs() {
        let (registry, id) = registry();
        let mut source = source(
            vec![frames(1000, 0.5, 0.25), frames(1000, 0.5, 0.25), frames(1000, 0.5, 0.25)],
            &registry,
            id,
            false,
        );
        let (l, r) = last_pair(source.next(Duration::ZERO));
        assert!((l - 0.5).abs() < 1e-5 && (r - 0.25).abs() < 1e-5);
        registry.edit(id, |m| m.strips[0].level_db = -6.0206).expect("edited");
        let (l, r) = last_pair(source.next(Duration::ZERO));
        assert!((l - 0.25).abs() < 1e-3 && (r - 0.125).abs() < 1e-3);
        registry.edit(id, |m| m.strips[0].mute = true).expect("edited");
        let (l, r) = last_pair(source.next(Duration::ZERO));
        assert_eq!((l, r), (0.0, 0.0));
    }

    #[test]
    fn the_meters_of_the_mix_follow_what_is_mixed() {
        let (registry, id) = registry();
        let mut source = source(vec![frames(1000, 0.5, 0.25)], &registry, id, false);
        source.next(Duration::ZERO);
        let live = registry.get(id).expect("live");
        assert!(live.meters.strip(Source::Fader(1)) > 0.49);
        assert!(live.meters.out() > 0.49);
    }

    #[test]
    fn a_deleted_mix_or_a_change_between_mono_and_stereo_ends_the_source() {
        let (registry, id) = registry();
        let mut source = source(vec![frames(10, 0.1, 0.1)], &registry, id, false);
        registry.edit(id, |m| m.stereo = false).expect("edited");
        assert!(matches!(source.next(Duration::ZERO), Feed::End));
        let (registry, id) = self::registry();
        let mut source = self::source(vec![frames(10, 0.1, 0.1)], &registry, id, false);
        registry.remove(id).expect("deleted");
        assert!(matches!(source.next(Duration::ZERO), Feed::End));
    }

    #[test]
    fn a_mono_mix_can_be_written_on_two_channels_for_what_takes_stereo_only() {
        let (registry, id) = registry();
        registry.edit(id, |m| m.stereo = false).expect("edited");
        let mut source = source(vec![frames(1000, 0.5, 0.25)], &registry, id, true);
        assert_eq!(source.width(), 2);
        let (l, r) = last_pair(source.next(Duration::ZERO));
        assert!((l - 0.375).abs() < 1e-5 && l == r);
    }

    #[test]
    fn the_lanes_follow_the_tracks_of_the_capture_and_leave_out_what_it_lacks() {
        let capture = Capture {
            node_name: "n".into(),
            description: String::new(),
            kind: CaptureKind::Multitrack,
            product_id: None,
            channels: 16,
            positions: Vec::new(),
            rate: 48_000,
            native_format: None,
            sysfs: None,
        };
        let (set, lanes) =
            plan(&capture, &[Source::Combo(1), Source::Fader(1), Source::Bluetooth, Source::Combo(2)]);
        assert_eq!(set.0, [Source::Combo(1), Source::Bluetooth, Source::Combo(2)]);
        assert_eq!(lanes[0].1, Lane { offset: 0, stereo: false });
        assert_eq!(lanes[1].1, Lane { offset: 1, stereo: true });
        assert_eq!(lanes[2].1, Lane { offset: 3, stereo: false });
    }
}
