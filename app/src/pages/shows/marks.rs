//! What a plan touches, as the preview of a restore draws it on the picture of the console: the
//! channels and pads that are written to, where a danger is, and the faders that a hand must move.

use openstentor_device::restore::{Danger, FaderMove, ItemRef, Plan, Step};

use crate::{PadMark, StripMark};

/// The most pads of a bank the picture draws.
const PADS: usize = 16;

fn rings_key(danger: Danger) -> bool {
    matches!(danger, Danger::Phantom | Danger::GainRaise)
}

fn rings_mute(danger: Danger) -> bool {
    matches!(danger, Danger::Louder)
}

fn strip_mark(marks: &mut Vec<StripMark>, channel: usize) -> &mut StripMark {
    if marks.len() <= channel {
        marks.resize(channel + 1, StripMark::default());
    }
    &mut marks[channel]
}

fn pad_mark(marks: &mut Vec<PadMark>, pad: usize) -> &mut PadMark {
    if marks.len() <= pad {
        marks.resize(pad + 1, PadMark::default());
    }
    &mut marks[pad]
}

/// Lights a mark from `stage` on, keeping the earliest stage that writes to it.
fn light(lit: &mut bool, from: &mut i32, stage: i32) {
    *from = if *lit { (*from).min(stage) } else { stage };
    *lit = true;
}

/// The marks of the steps that `chosen` keeps, of every danger of the plan whether it is allowed
/// or not, and of the faders to move by hand.
pub(super) fn of_plan(plan: &Plan, chosen: impl Fn(&Step) -> bool) -> (Vec<StripMark>, Vec<PadMark>) {
    let mut strips: Vec<StripMark> = Vec::new();
    let mut pads: Vec<PadMark> = Vec::new();
    for step in plan.steps.iter().chain(&plan.dangerous) {
        let stage = step.stage as i32;
        let kept = chosen(step);
        for item in &step.items {
            match item {
                ItemRef::Channel(c) => {
                    let Some(c) = plan.channel_in_show(*c) else { continue };
                    let mark = strip_mark(&mut strips, c);
                    if kept {
                        light(&mut mark.lit, &mut mark.stage, stage);
                    }
                    mark.key_ring |= step.dangers.iter().any(|d| rings_key(*d));
                    mark.mute_ring |= step.dangers.iter().any(|d| rings_mute(*d));
                }
                ItemRef::Pad(p) => {
                    let Some(p) = usize::try_from(*p).ok().filter(|p| *p < PADS) else { continue };
                    let mark = pad_mark(&mut pads, p);
                    if kept {
                        light(&mut mark.lit, &mut mark.stage, stage);
                    }
                    mark.ring |= !step.dangers.is_empty();
                }
                _ => {}
            }
        }
    }
    for FaderMove { strip, current, target, .. } in &plan.faders {
        let mark = strip_mark(&mut strips, *strip);
        light(&mut mark.lit, &mut mark.stage, 1);
        mark.hand = true;
        mark.now = *current;
        mark.target = *target;
    }
    (strips, pads)
}

#[cfg(test)]
mod tests {
    use openstentor_device::restore::{Category, Stage};

    use super::*;

    fn step(items: Vec<ItemRef>, dangers: Vec<Danger>, stage: Stage) -> Step {
        Step {
            category: Category::Channels,
            stage,
            description: String::new(),
            title: String::new(),
            owner: String::new(),
            label: String::new(),
            from: String::new(),
            to: String::new(),
            items,
            dangers,
            writes: Vec::new(),
        }
    }

    #[test]
    fn what_is_written_is_lit_and_a_danger_rings_where_it_is() {
        let plan = Plan {
            steps: vec![
                step(vec![ItemRef::Channel(0)], vec![], Stage::Processing),
                step(vec![ItemRef::Pad(2)], vec![], Stage::Pads),
            ],
            dangerous: vec![
                step(vec![ItemRef::Channel(0)], vec![Danger::GainRaise], Stage::Inputs),
                step(vec![ItemRef::Channel(2)], vec![Danger::Louder], Stage::Inputs),
            ],
            faders: vec![FaderMove { strip: 1, label: "Fader 2".into(), current: 0.7, target: 0.5 }],
            ..Plan::default()
        };
        let (strips, pads) = of_plan(&plan, |_| true);
        assert_eq!(strips.len(), 3);
        assert!(strips[0].lit && strips[0].key_ring && !strips[0].mute_ring);
        assert_eq!(strips[0].stage, Stage::Inputs as i32, "the earliest stage writes first");
        assert!(strips[2].lit && strips[2].mute_ring && !strips[2].key_ring);
        assert!(strips[1].hand && strips[1].lit && (strips[1].now, strips[1].target) == (0.7, 0.5));
        assert!(pads[2].lit && !pads[2].ring && !pads[0].lit);
    }

    #[test]
    fn a_change_that_is_not_chosen_is_not_lit_but_its_danger_still_rings() {
        let plan = Plan {
            dangerous: vec![step(vec![ItemRef::Channel(1)], vec![Danger::Phantom], Stage::Inputs)],
            ..Plan::default()
        };
        let (strips, _) = of_plan(&plan, |_| false);
        assert!(!strips[1].lit && strips[1].key_ring);
    }
    #[test]
    fn a_show_of_another_model_is_lit_on_its_own_channels() {
        let plan = Plan {
            steps: vec![step(vec![ItemRef::Channel(2)], vec![], Stage::Processing)],
            other_model: Some([(2, 8)].into()),
            ..Plan::default()
        };
        let (strips, _) = of_plan(&plan, |_| true);
        assert_eq!(strips.len(), 9);
        assert!(strips[8].lit && !strips[2].lit);
    }
}
