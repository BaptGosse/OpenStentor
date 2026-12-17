//! Which source plays on which fader, as a person arranges it before anything is written.
//!
//! An [`Arrangement`] is the source of every fader. A [`Draft`] is an arrangement being edited, from
//! the one of the console, by dragging or by choosing. [`plan`] turns the difference into writes of
//! `channelInputSource`, one at a time, in an order in which a source is never on two faders, not even
//! for an instant. Nothing here reaches the console.

use std::fmt;

use openstentor_i18n::tr;
use openstentor_protocol::{Change, Node, Value};

use crate::controls;
use crate::inputs::{self, NO_SOURCE, Source, SourceKind};
use crate::layout::{Layout, Model};
use crate::level::FADER_STEPS;

/// Why an arrangement cannot be made or written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fault {
    /// The console has no such fader.
    NoFader(usize),
    /// The source uses an input that the source of this fader already uses: a stereo pair and one of
    /// its two inputs cannot be on two faders.
    Overlaps { fader: String },
    /// The same source is on two faders.
    Twice(String),
    /// The arrangement is not about the faders of this console.
    Size,
    /// The console has no such source.
    Missing(String),
    /// No order of writes leads there.
    Stuck,
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Fault::NoFader(index) => {
                f.write_str(&tr!("The console has no fader {fader}.", fader = index + 1))
            }
            Fault::Overlaps { fader } => f.write_str(&tr!(
                "That source uses an input that fader {fader} already plays.",
                fader = fader
            )),
            Fault::Twice(source) => f.write_str(&tr!("{source} would be on two faders.", source = source)),
            Fault::Size => {
                f.write_str(&tr!("The faders of the console are not the ones of this arrangement."))
            }
            Fault::Missing(source) => {
                f.write_str(&tr!("The console has no source called {source}.", source = source))
            }
            Fault::Stuck => f.write_str(&tr!("No order of changes leads to this arrangement.")),
        }
    }
}

impl std::error::Error for Fault {}

/// What a source needs of the console: a stereo pair is two combo inputs, any other source is one.
fn parts(source: i64) -> [i64; 2] {
    match source {
        4 => [0, 1],
        5 => [1, 2],
        6 => [2, 3],
        other => [other, other],
    }
}

fn overlap(a: i64, b: i64) -> bool {
    a >= 0 && b >= 0 && parts(a).iter().any(|i| parts(b).contains(i))
}

fn is_pair(source: i64) -> bool {
    matches!(Source::from_id(source), Source::Pair(_))
}

fn label(index: usize, physical: usize) -> String {
    if (physical..physical + 5).contains(&index) && index < 9 {
        format!("V{}", index - physical + 1)
    } else {
        format!("{}", index + 1)
    }
}

/// The source of each channel, in the order of the faders: the physical ones, then the virtual ones.
/// A console can have channels that no fader belongs to: they cannot be arranged, but the sources
/// they play stay out of the list of those that are free.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Arrangement {
    sources: Vec<Option<i64>>,
    faders: usize,
    physical: usize,
}

impl Arrangement {
    /// What the faders of the console in `tree` play now.
    pub fn of(tree: &Node) -> Arrangement {
        let faders = controls::strips(tree).iter().filter(|s| s.channel.is_some()).count();
        let channels = tree.children_named("CHANNEL").count();
        Arrangement {
            sources: (0..channels).map(|c| inputs::channel_source(tree, c)).collect(),
            faders: faders.min(channels),
            physical: Layout::of(tree).physical_faders,
        }
    }

    /// An arrangement of `sources`, all of them on faders.
    pub fn new(sources: Vec<Option<i64>>, physical: usize) -> Arrangement {
        Arrangement { faders: sources.len(), sources, physical }
    }

    /// The sources of the faders as numbers, `-1` for a free fader: the form that is kept in a file.
    pub fn ids(&self) -> Vec<i64> {
        self.sources.iter().take(self.faders).map(|s| s.unwrap_or(NO_SOURCE)).collect()
    }

    /// Sources read back from [`Arrangement::ids`]; anything below zero is a free fader.
    pub fn from_ids(ids: &[i64], physical: usize) -> Arrangement {
        Arrangement::new(ids.iter().map(|i| Some(*i).filter(|i| *i >= 0)).collect(), physical)
    }

    /// The faders that can be arranged.
    pub fn len(&self) -> usize {
        self.faders
    }

    pub fn is_empty(&self) -> bool {
        self.faders == 0
    }

    /// The source of every channel, those without a fader last.
    pub fn sources(&self) -> &[Option<i64>] {
        &self.sources
    }

    pub fn get(&self, fader: usize) -> Option<i64> {
        self.sources.get(fader).copied().flatten()
    }

    /// The fader that plays `source`.
    pub fn holder(&self, source: i64) -> Option<usize> {
        self.sources.iter().position(|s| *s == Some(source))
    }

    /// How the fader is told: its number, or `V1` to `V5` for a virtual one.
    pub fn label(&self, fader: usize) -> String {
        label(fader, self.physical)
    }

    pub fn physical(&self) -> usize {
        self.physical
    }

    /// The faders that do not play the same here and in `other`.
    pub fn differs(&self, other: &Arrangement) -> Vec<usize> {
        (0..self.sources.len().max(other.sources.len())).filter(|f| self.get(*f) != other.get(*f)).collect()
    }

    /// Whether no source is on two faders, and none shares an input with another.
    pub fn check(&self) -> Result<(), Fault> {
        for (a, first) in self.sources.iter().enumerate() {
            let Some(first) = first else { continue };
            for (b, second) in self.sources.iter().enumerate().skip(a + 1) {
                let Some(second) = second else { continue };
                if first == second {
                    return Err(Fault::Twice(Source::from_id(*first).shown()));
                }
                if overlap(*first, *second) {
                    return Err(Fault::Overlaps { fader: self.label(b) });
                }
            }
        }
        Ok(())
    }

    /// Puts `source` on `fader`. A source that is on another fader changes places with the one that was
    /// here; a source that is on none sends the one that was here out of the arrangement.
    pub fn place(&mut self, source: i64, fader: usize) -> Result<(), Fault> {
        if fader >= self.faders {
            return Err(Fault::NoFader(fader));
        }
        match self.holder(source) {
            Some(from) if from == fader => Ok(()),
            Some(from) if from >= self.faders => Err(Fault::Overlaps { fader: self.label(from) }),
            Some(from) => {
                self.sources.swap(from, fader);
                Ok(())
            }
            None => {
                let clash = self
                    .sources
                    .iter()
                    .enumerate()
                    .find(|(j, s)| *j != fader && s.is_some_and(|s| overlap(s, source)));
                if let Some((other, _)) = clash {
                    return Err(Fault::Overlaps { fader: self.label(other) });
                }
                self.sources[fader] = Some(source);
                Ok(())
            }
        }
    }

    /// Makes two faders change sources.
    pub fn swap(&mut self, a: usize, b: usize) -> Result<(), Fault> {
        for fader in [a, b] {
            if fader >= self.faders {
                return Err(Fault::NoFader(fader));
            }
        }
        self.sources.swap(a, b);
        Ok(())
    }

    /// Takes the source off `fader` and returns it.
    pub fn free(&mut self, fader: usize) -> Result<Option<i64>, Fault> {
        let slot =
            self.sources.get_mut(fader).filter(|_| fader < self.faders).ok_or(Fault::NoFader(fader))?;
        Ok(slot.take())
    }

    /// The sources that are on no fader here, in the order of their numbers: the ones the console
    /// has and `base` can give, without those that share an input with a source that is placed.
    /// Stereo pairs are made on the Channels page; they are offered only when `base` has them.
    pub fn pool(&self, tree: &Node, base: &Arrangement) -> Vec<i64> {
        let layout = Layout::of(tree);
        let mut ids: Vec<i64> = inputs::inputs(tree).iter().map(|i| i.id).collect();
        ids.sort_unstable();
        ids.dedup();
        ids.retain(|id| {
            let source = Source::from_id(*id);
            let known = base.holder(*id).is_some();
            let offered = source.exists_on(&layout) && source.kind() != SourceKind::Stereo;
            (known || offered) && !self.sources.iter().flatten().any(|placed| overlap(*placed, *id))
        });
        ids
    }

    /// The arrangement after `steps`.
    pub fn after(&self, steps: &[Step]) -> Arrangement {
        let mut out = self.clone();
        for step in steps {
            if let Some(slot) = out.sources.get_mut(step.fader) {
                *slot = step.to;
            }
        }
        out
    }
}

/// One write: `fader` plays `to` instead of `from`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    pub fader: usize,
    pub from: Option<i64>,
    pub to: Option<i64>,
}

/// The writes that lead from `from` to `to`, one at a time. A source is never on two faders, not
/// even for an instant: a fader that is to be free is emptied first, then each fader takes the source
/// it is to play once nobody else plays it, and when every fader waits for another one (two faders
/// that change places) one of them is emptied to begin. A stereo pair only goes on a fader that was
/// emptied.
pub fn plan(tree: &Node, from: &Arrangement, to: &Arrangement) -> Result<Vec<Step>, Fault> {
    if from.sources.len() != to.sources.len() || from.faders != to.faders {
        return Err(Fault::Size);
    }
    to.check()?;
    for id in to.sources.iter().flatten() {
        if inputs::input_path(tree, *id).is_none() {
            return Err(Fault::Missing(Source::from_id(*id).shown()));
        }
    }
    let n = from.sources.len();
    let mut now = from.sources.clone();
    let mut steps = Vec::new();
    for fader in 0..n {
        if now[fader] != to.sources[fader] && to.sources[fader].is_none() {
            steps.push(Step { fader, from: now[fader], to: None });
            now[fader] = None;
        }
    }
    for _ in 0..=3 * n + 3 {
        let pending: Vec<usize> = (0..n).filter(|f| now[*f] != to.sources[*f]).collect();
        if pending.is_empty() {
            return Ok(steps);
        }
        let taken = |now: &[Option<i64>], fader: usize, source: i64| {
            now.iter().enumerate().any(|(j, s)| j != fader && s.is_some_and(|s| overlap(s, source)))
        };
        let ready =
            pending.iter().copied().find(|f| to.sources[*f].is_some_and(|source| !taken(&now, *f, source)));
        match ready {
            Some(fader) => {
                let Some(source) = to.sources[fader] else { return Err(Fault::Stuck) };
                if is_pair(source) && now[fader].is_some() {
                    steps.push(Step { fader, from: now[fader], to: None });
                    now[fader] = None;
                }
                steps.push(Step { fader, from: now[fader], to: Some(source) });
                now[fader] = Some(source);
            }
            None => {
                let wanted = |held: i64, fader: usize| {
                    pending.iter().any(|p| *p != fader && to.sources[*p].is_some_and(|s| overlap(s, held)))
                };
                let blocker = pending
                    .iter()
                    .copied()
                    .find(|f| now[*f].is_some_and(|held| wanted(held, *f)))
                    .or_else(|| pending.iter().copied().find(|f| now[*f].is_some()))
                    .ok_or(Fault::Stuck)?;
                steps.push(Step { fader: blocker, from: now[blocker], to: None });
                now[blocker] = None;
            }
        }
    }
    Err(Fault::Stuck)
}

/// The writes of `steps`: `channelInputSource` of the channel at each fader. A step to a source the
/// console does not have gives none.
pub fn writes(tree: &Node, steps: &[Step]) -> Vec<Change> {
    steps.iter().filter_map(|s| inputs::channel_source_write(tree, s.fader, s.to)).collect()
}

/// A fader that is up and not muted, whose source changes: what arrives there is heard at once.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Heard {
    pub fader: usize,
    pub source: i64,
    /// A microphone, which can feed back into the speakers or the headphones.
    pub microphone: bool,
}

/// Where the arrangement `to` brings a source to a fader that is up and not muted.
pub fn heard(tree: &Node, from: &Arrangement, to: &Arrangement) -> Vec<Heard> {
    let strips = controls::strips(tree);
    from.differs(to)
        .into_iter()
        .filter_map(|fader| {
            let source = to.get(fader)?;
            let strip = strips.get(fader)?;
            let muted = strip
                .channel
                .as_ref()
                .and_then(|c| tree.at(c))
                .and_then(|c| c.prop("channelOutputMute"))
                .and_then(Value::as_bool)
                == Some(true);
            let node = tree.at(&strip.fader)?;
            let max = node.prop("faderMax").and_then(Value::as_i64).filter(|m| *m > 0).unwrap_or(FADER_STEPS);
            let up = node.prop("faderLevel").and_then(Value::as_i64).is_some_and(|l| l * 50 >= max);
            (up && !muted).then(|| Heard {
                fader,
                source,
                microphone: matches!(
                    Source::from_id(source).kind(),
                    SourceKind::Microphone | SourceKind::Stereo | SourceKind::Wireless
                ),
            })
        })
        .collect()
}

/// An arrangement that was brought back from a file or from the factory, as far as this console can
/// have it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fitted {
    pub arrangement: Arrangement,
    /// Sources that the console does not have, or that clash with another one, and were left out.
    pub left_out: Vec<i64>,
}

/// `wanted` as far as the console in `tree` can have it, from the arrangement `current`: a source the
/// console does not have, or that shares an input with one already placed, leaves its fader free. A
/// fader that `wanted` does not speak of keeps its source unless a placed one claims it.
pub fn fit(tree: &Node, current: &Arrangement, wanted: &[Option<i64>]) -> Fitted {
    let layout = Layout::of(tree);
    let has = |id: i64| inputs::input_path(tree, id).is_some() && Source::from_id(id).exists_on(&layout);
    let mut placed: Vec<Option<i64>> = current.sources.clone();
    for slot in placed.iter_mut().take(current.faders) {
        *slot = None;
    }
    let mut left_out = Vec::new();
    let mut take = |fader: usize, source: i64, placed: &mut Vec<Option<i64>>| {
        let clash = placed.iter().flatten().any(|p| overlap(*p, source));
        if has(source) && !clash {
            placed[fader] = Some(source);
        } else {
            left_out.push(source);
        }
    };
    for fader in 0..current.faders {
        if let Some(Some(source)) = wanted.get(fader).copied() {
            take(fader, source, &mut placed);
        }
    }
    for fader in wanted.len()..current.faders {
        if let Some(source) = current.get(fader)
            && !placed.iter().flatten().any(|p| overlap(*p, source))
        {
            placed[fader] = Some(source);
        }
    }
    Fitted {
        arrangement: Arrangement { sources: placed, faders: current.faders, physical: current.physical },
        left_out,
    }
}

/// The assignment of a console that was never touched, after the guides: the four combo inputs, then
/// Bluetooth and the sound pads, then USB 1, USB 1 chat and USB 2 on the virtual faders; on a Duo the
/// two combo inputs, Bluetooth and the pads, then the same three. `None` for a model whose assignment
/// is not known.
pub fn as_new(tree: &Node, current: &Arrangement) -> Option<Fitted> {
    let list: &[i64] = match Layout::of(tree).model {
        Model::ProII => &[0, 1, 2, 3, 10, 11, 7, 8, 9],
        Model::Duo => &[0, 1, 10, 11, 7, 8, 9],
        Model::Unknown(_) => return None,
    };
    let wanted: Vec<Option<i64>> = list.iter().map(|id| Some(*id)).collect();
    Some(fit(tree, current, &wanted))
}

/// What the person holds while arranging.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hold {
    /// A fader, occupied or free.
    Fader(usize),
    /// A source that is on no fader.
    Source(i64),
}

/// What was pressed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    Fader(usize),
    /// A source of the list of those that are on no fader.
    Pool(i64),
    /// The place where a fader is freed.
    Free,
}

/// What a press or a drop did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Done {
    Held(Hold),
    Released,
    Moved,
    Swapped,
    Freed,
    Nothing,
    Refused(Fault),
}

/// An arrangement being edited, from the one of the console. Nothing is written.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Draft {
    base: Arrangement,
    now: Arrangement,
    held: Option<Hold>,
}

impl Draft {
    pub fn new(base: Arrangement) -> Draft {
        Draft { now: base.clone(), base, held: None }
    }

    /// The arrangement of the console, as the draft started from it.
    pub fn base(&self) -> &Arrangement {
        &self.base
    }

    /// The arrangement being made.
    pub fn now(&self) -> &Arrangement {
        &self.now
    }

    pub fn held(&self) -> Option<Hold> {
        self.held
    }

    /// The faders that will change.
    pub fn changed(&self) -> Vec<usize> {
        self.base.differs(&self.now)
    }

    /// Brings every fader back to the console and lets go of what is held.
    pub fn reset(&mut self) {
        self.now = self.base.clone();
        self.held = None;
    }

    /// Replaces the arrangement being made, for one that was kept or fitted.
    pub fn set(&mut self, now: Arrangement) {
        if now.sources.len() == self.base.sources.len() && now.faders == self.base.faders {
            self.now = now;
            self.held = None;
        }
    }

    /// The console now has `base`. True when that is not what the draft started from: the draft is then
    /// started again from it, since what was decided was decided against another arrangement.
    pub fn rebase(&mut self, base: Arrangement) -> bool {
        if base == self.base {
            return false;
        }
        *self = Draft::new(base);
        true
    }

    pub fn let_go(&mut self) {
        self.held = None;
    }

    /// Presses a fader, a source of the list, or the place where faders are freed: choose, then choose
    /// where it goes.
    pub fn press(&mut self, pick: Pick) -> Done {
        let held = self.held.take();
        match (held, pick) {
            (None, Pick::Fader(fader)) if fader < self.now.len() => self.hold(Hold::Fader(fader)),
            (None, Pick::Pool(source)) => self.hold(Hold::Source(source)),
            (Some(Hold::Fader(a)), Pick::Fader(b)) if a == b => Done::Released,
            (Some(Hold::Fader(a)), Pick::Fader(b)) => self.swapped(a, b),
            (Some(Hold::Fader(a)), Pick::Pool(source)) => self.put(source, a),
            (Some(Hold::Fader(a)), Pick::Free) => self.freed(a),
            (Some(Hold::Source(s)), Pick::Fader(b)) => self.put(s, b),
            (Some(Hold::Source(s)), Pick::Pool(t)) if s == t => Done::Released,
            (Some(Hold::Source(_)), Pick::Pool(t)) => self.hold(Hold::Source(t)),
            (Some(Hold::Source(_)), Pick::Free) => Done::Released,
            (None, _) => Done::Nothing,
        }
    }

    /// Drops what was dragged onto a fader (`Some`) or onto the list of sources that are on no fader
    /// (`None`).
    pub fn drop_on(&mut self, what: Hold, onto: Option<usize>) -> Done {
        self.held = None;
        match (what, onto) {
            (Hold::Fader(a), Some(b)) if a == b => Done::Nothing,
            (Hold::Fader(a), Some(b)) => self.swapped(a, b),
            (Hold::Source(s), Some(b)) => self.put(s, b),
            (Hold::Fader(a), None) => self.freed(a),
            (Hold::Source(_), None) => Done::Nothing,
        }
    }

    fn hold(&mut self, what: Hold) -> Done {
        self.held = Some(what);
        Done::Held(what)
    }

    fn swapped(&mut self, a: usize, b: usize) -> Done {
        match self.now.swap(a, b) {
            Ok(()) if self.now.get(a).is_none() && self.now.get(b).is_none() => Done::Nothing,
            Ok(()) if self.now.get(a).is_none() || self.now.get(b).is_none() => Done::Moved,
            Ok(()) => Done::Swapped,
            Err(fault) => Done::Refused(fault),
        }
    }

    fn put(&mut self, source: i64, fader: usize) -> Done {
        let moved = self.now.holder(source).is_some();
        let before = self.now.get(fader);
        match self.now.place(source, fader) {
            Ok(()) if before == Some(source) => Done::Nothing,
            Ok(()) if moved && before.is_some() => Done::Swapped,
            Ok(()) => Done::Moved,
            Err(fault) => Done::Refused(fault),
        }
    }

    fn freed(&mut self, fader: usize) -> Done {
        match self.now.free(fader) {
            Ok(Some(_)) => Done::Freed,
            Ok(None) => Done::Nothing,
            Err(fault) => Done::Refused(fault),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SimulatedConsole;

    fn pro() -> Node {
        SimulatedConsole::realistic().tree.expect("tree")
    }

    fn duo() -> Node {
        SimulatedConsole::duo().tree.expect("tree")
    }

    fn arrangement(sources: &[i64]) -> Arrangement {
        Arrangement::from_ids(sources, 6)
    }

    fn run(tree: &Node, from: &Arrangement, to: &Arrangement) -> Vec<Step> {
        let steps = plan(tree, from, to).expect("plan");
        let mut now = from.clone();
        for step in &steps {
            assert_eq!(now.get(step.fader), step.from, "{step:?}");
            now = now.after(&[*step]);
            assert!(now.check().is_ok(), "a source is on two faders after {step:?}: {now:?}");
        }
        assert_eq!(&now, to);
        steps
    }

    #[test]
    fn the_arrangement_of_a_console_is_read_fader_by_fader() {
        let tree = pro();
        let now = Arrangement::of(&tree);
        assert_eq!(now.len(), 9);
        assert_eq!(now.sources().len(), 10, "the tenth channel has no fader");
        assert_eq!(now.physical(), 6);
        assert_eq!(now.label(0), "1");
        assert_eq!(now.label(6), "V1");
        assert_eq!(Arrangement::of(&duo()).physical(), 4);
        assert!(now.check().is_ok());
    }

    #[test]
    fn two_faders_that_change_places_never_have_a_source_twice() {
        let tree = pro();
        let from = arrangement(&[0, 1, 2, 3, 10, 11, 7, 8, 9]);
        let mut to = from.clone();
        to.swap(6, 7).expect("swap");
        let steps = run(&tree, &from, &to);
        assert_eq!(steps.len(), 3);
    }

    #[test]
    fn a_cycle_of_three_is_broken_once() {
        let tree = pro();
        let from = arrangement(&[0, 1, 2, 3, 10, 11, 7, 8, 9]);
        let to = arrangement(&[1, 2, 0, 3, 10, 11, 7, 8, 9]);
        let steps = run(&tree, &from, &to);
        assert_eq!(steps.len(), 4);
    }

    #[test]
    fn a_source_goes_to_a_free_fader_in_one_write_and_a_freed_fader_comes_first() {
        let tree = pro();
        let from = arrangement(&[0, 1, 2, 3, -1, 11, 7, 8, 9]);
        let to = arrangement(&[0, 1, 2, -1, 3, 11, 7, 8, 9]);
        let steps = run(&tree, &from, &to);
        assert_eq!(steps.len(), 2);
        assert_eq!(steps[0], Step { fader: 3, from: Some(3), to: None });
        assert_eq!(steps[1], Step { fader: 4, from: None, to: Some(3) });
    }

    #[test]
    fn a_source_from_the_list_replaces_the_one_on_the_fader() {
        let tree = pro();
        let from = arrangement(&[0, 1, 2, 3, 10, 11, 7, 8, 9]);
        let mut to = from.clone();
        to.place(12, 4).expect("place");
        let steps = run(&tree, &from, &to);
        assert_eq!(steps, [Step { fader: 4, from: Some(10), to: Some(12) }]);
    }

    #[test]
    fn a_stereo_pair_goes_on_an_emptied_fader() {
        let tree = pro();
        let from = arrangement(&[0, 1, 2, 3, 10, 11, 7, 8, 9]);
        let mut to = from.clone();
        to.place(4, 4).expect_err("the inputs are on other faders");
        let mut freed = from.clone();
        freed.free(0).expect("free");
        freed.free(1).expect("free");
        let mut with_pair = freed.clone();
        with_pair.place(4, 4).expect("place");
        let steps = run(&tree, &from, &with_pair);
        let at = steps.iter().position(|s| s.to == Some(4)).expect("the pair is written");
        assert_eq!(steps[at - 1], Step { fader: 4, from: Some(10), to: None });
    }

    #[test]
    fn a_pair_and_one_of_its_inputs_are_never_on_two_faders() {
        let mut now = arrangement(&[4, -1, 2, 3, 10, 11, 7, 8, 9]);
        assert_eq!(now.place(1, 1), Err(Fault::Overlaps { fader: "1".into() }));
        assert_eq!(now.place(2, 1), Ok(()), "a source that is on a fader changes places with it");
        assert_eq!(arrangement(&[0, 4]).check(), Err(Fault::Overlaps { fader: "2".into() }));
        assert_eq!(arrangement(&[3, 3]).check(), Err(Fault::Twice("Input 4".into())));
    }

    #[test]
    fn the_list_holds_what_is_on_no_fader_and_leaves_out_the_pairs_it_cannot_make() {
        let tree = pro();
        let base = arrangement(&[0, 1, 2, 3, 10, 11, 7, 8, 9]);
        let mut now = base.clone();
        let pool = now.pool(&tree, &base);
        assert!(!pool.contains(&4) && !pool.contains(&0), "a pair is offered only when it was on a fader");
        assert!(pool.contains(&12) && pool.contains(&13));
        now.free(0).expect("free");
        assert!(now.pool(&tree, &base).contains(&0));
        let real = Arrangement::of(&tree);
        assert!(!real.pool(&tree, &real).contains(&9), "the channel without a fader still plays USB 2");
        let mut paired = Arrangement::from_ids(&[4, -1, -1, 3, 10, 11, 7, 8, 9], 6);
        let with_pair = paired.clone();
        assert!(!paired.pool(&tree, &with_pair).contains(&0), "the pair claims input 1");
        paired.free(0).expect("free");
        let after = paired.pool(&tree, &with_pair);
        assert!(after.contains(&4) && after.contains(&0) && after.contains(&1));
    }

    #[test]
    fn a_duo_has_one_pair_and_two_combo_inputs() {
        let tree = duo();
        let now = Arrangement::of(&tree);
        assert_eq!(now.physical(), 4);
        let pool = now.pool(&tree, &now);
        assert!(!pool.contains(&2) && !pool.contains(&3), "a Duo has two combo inputs");
        assert!(!pool.contains(&5) && !pool.contains(&6));
    }

    #[test]
    fn a_plan_refuses_what_it_cannot_write() {
        let tree = pro();
        let from = Arrangement::of(&tree);
        assert_eq!(plan(&tree, &from, &arrangement(&[0, 1])), Err(Fault::Size));
        let mut twice = from.clone();
        twice.sources[1] = twice.sources[0];
        assert!(matches!(plan(&tree, &from, &twice), Err(Fault::Twice(_))));
        let mut missing = from.clone();
        missing.sources[1] = Some(99);
        assert!(matches!(plan(&tree, &from, &missing), Err(Fault::Missing(_))));
    }

    #[test]
    fn the_writes_are_the_source_of_the_channel_of_each_fader() {
        let tree = pro();
        let from = arrangement(&[0, 1, 2, 3, 10, 11, 7, 8, 9]);
        let mut to = from.clone();
        to.free(2).expect("free");
        let steps = plan(&tree, &from, &to).expect("plan");
        let changes = writes(&tree, &steps);
        assert_eq!(changes.len(), 1);
        assert!(
            matches!(&changes[0], Change::PropertyChanged { name, value, .. } if name == "channelInputSource" && *value == Value::Int(-1))
        );
    }

    #[test]
    fn a_source_that_arrives_on_a_fader_that_is_up_is_heard_at_once() {
        let tree = pro();
        let from = Arrangement::of(&tree);
        let mut to = from.clone();
        to.swap(0, 1).expect("swap");
        let warned = heard(&tree, &from, &to);
        assert_eq!(warned.len(), 2);
        assert!(warned.iter().all(|h| h.microphone), "microphones arrive on faders that are up: {warned:?}");
        let mut game = from.clone();
        game.swap(6, 7).expect("swap");
        assert!(heard(&tree, &from, &game).iter().all(|h| !h.microphone));
        assert!(heard(&tree, &from, &from).is_empty());
        let mut only_free = from.clone();
        only_free.free(0).expect("free");
        assert!(heard(&tree, &from, &only_free).is_empty(), "a fader that is freed plays nothing");
    }

    #[test]
    fn a_muted_channel_or_a_fader_at_the_bottom_is_not_heard() {
        let mut tree = pro();
        let strips = controls::strips(&tree);
        let from = Arrangement::of(&tree);
        let mut to = from.clone();
        to.swap(0, 1).expect("swap");
        for strip in strips.iter().take(2) {
            if let Some(c) = strip.channel.as_ref().and_then(|c| tree.at_mut(c)) {
                c.set("channelOutputMute", Value::Bool(true));
            }
        }
        assert!(heard(&tree, &from, &to).is_empty());
        for strip in strips.iter().take(2) {
            if let Some(c) = strip.channel.as_ref().and_then(|c| tree.at_mut(c)) {
                c.set("channelOutputMute", Value::Bool(false));
            }
            if let Some(f) = tree.at_mut(&strip.fader) {
                f.set("faderLevel", Value::Int(0));
            }
        }
        assert!(heard(&tree, &from, &to).is_empty());
    }

    #[test]
    fn a_kept_arrangement_is_fitted_to_the_console() {
        let tree = pro();
        let base = Arrangement::of(&tree);
        let fitted = fit(&tree, &base, &[Some(12), Some(77), Some(12), None, Some(4)]);
        assert_eq!(fitted.arrangement.get(0), Some(12));
        assert_eq!(fitted.arrangement.get(9), Some(9), "a channel without a fader is left as it is");
        assert_eq!(fitted.arrangement.get(1), None, "a source the console lacks leaves its fader free");
        assert_eq!(fitted.arrangement.get(2), None, "a source is never on two faders");
        assert_eq!(fitted.left_out, [77, 12]);
        assert!(fitted.arrangement.check().is_ok());
        let past_the_list = fit(&tree, &base, &[Some(12)]);
        assert_eq!(past_the_list.arrangement.get(8), base.get(8), "a fader the file does not speak of stays");
    }

    #[test]
    fn a_new_console_has_the_assignment_of_its_guide() {
        let tree = pro();
        let fitted = as_new(&tree, &Arrangement::of(&tree)).expect("known model");
        assert_eq!(fitted.arrangement.ids(), [0, 1, 2, 3, 10, 11, 7, 8, -1]);
        assert_eq!(fitted.left_out, [9], "USB 2 plays on the channel that has no fader");
        let tree = duo();
        let fitted = as_new(&tree, &Arrangement::of(&tree)).expect("known model");
        assert_eq!(&fitted.arrangement.ids()[..7], [0, 1, 10, 11, 7, 8, 9]);
    }

    #[test]
    fn pressing_picks_up_and_puts_down() {
        let mut draft = Draft::new(arrangement(&[0, 1, 2, -1]));
        assert_eq!(draft.press(Pick::Fader(0)), Done::Held(Hold::Fader(0)));
        assert_eq!(draft.press(Pick::Fader(1)), Done::Swapped);
        assert_eq!(draft.now().ids(), [1, 0, 2, -1]);
        assert_eq!(draft.press(Pick::Fader(2)), Done::Held(Hold::Fader(2)));
        assert_eq!(draft.press(Pick::Fader(3)), Done::Moved);
        assert_eq!(draft.now().ids(), [1, 0, -1, 2]);
        assert_eq!(draft.changed(), [0, 1, 2, 3]);
        assert_eq!(draft.press(Pick::Fader(3)), Done::Held(Hold::Fader(3)));
        assert_eq!(draft.press(Pick::Free), Done::Freed);
        assert_eq!(draft.now().ids(), [1, 0, -1, -1]);
        assert_eq!(draft.held(), None);
        draft.reset();
        assert!(draft.changed().is_empty());
    }

    #[test]
    fn a_source_of_the_list_goes_on_a_fader_and_the_fader_can_be_chosen_first() {
        let mut draft = Draft::new(arrangement(&[0, 1, 2, -1]));
        assert_eq!(draft.press(Pick::Pool(12)), Done::Held(Hold::Source(12)));
        assert_eq!(draft.press(Pick::Pool(13)), Done::Held(Hold::Source(13)));
        assert_eq!(draft.press(Pick::Fader(3)), Done::Moved);
        assert_eq!(draft.now().get(3), Some(13));
        assert_eq!(draft.press(Pick::Fader(0)), Done::Held(Hold::Fader(0)));
        assert_eq!(draft.press(Pick::Pool(12)), Done::Moved);
        assert_eq!(draft.now().get(0), Some(12));
        assert_eq!(draft.press(Pick::Pool(12)), Done::Held(Hold::Source(12)));
        assert_eq!(draft.press(Pick::Pool(12)), Done::Released);
        assert_eq!(draft.press(Pick::Fader(3)), Done::Held(Hold::Fader(3)));
        assert_eq!(draft.press(Pick::Fader(3)), Done::Released);
    }

    #[test]
    fn dropping_swaps_moves_and_frees() {
        let mut draft = Draft::new(arrangement(&[0, 1, -1, -1]));
        assert_eq!(draft.drop_on(Hold::Fader(0), Some(1)), Done::Swapped);
        assert_eq!(draft.drop_on(Hold::Fader(0), Some(2)), Done::Moved);
        assert_eq!(draft.drop_on(Hold::Fader(1), Some(1)), Done::Nothing);
        assert_eq!(draft.drop_on(Hold::Source(12), Some(3)), Done::Moved);
        assert_eq!(draft.drop_on(Hold::Source(13), Some(3)), Done::Moved);
        assert_eq!(draft.drop_on(Hold::Fader(3), None), Done::Freed);
        assert_eq!(draft.drop_on(Hold::Source(13), None), Done::Nothing);
        assert!(matches!(draft.drop_on(Hold::Source(13), Some(9)), Done::Refused(Fault::NoFader(9))));
    }

    #[test]
    fn a_draft_that_the_console_outran_starts_again() {
        let mut draft = Draft::new(arrangement(&[0, 1, 2]));
        draft.press(Pick::Fader(0));
        draft.press(Pick::Fader(1));
        assert!(!draft.rebase(arrangement(&[0, 1, 2])));
        assert_eq!(draft.changed().len(), 2);
        assert!(draft.rebase(arrangement(&[0, 1, 5])));
        assert!(draft.changed().is_empty() && draft.held().is_none());
    }
}
