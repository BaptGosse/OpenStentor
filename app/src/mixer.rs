//! What each kind of mixer is and can do: the one place that says it. A page, a tab or a section is
//! offered only when the mixer of the window has its function.

pub mod rows;

use openstentor_device::discovery::Model;
use slint::ComponentHandle;

use crate::{AppWindow, Mixer, MixerKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Vacant,
    ProII,
    Duo,
    Goxlr,
    GoxlrMini,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Rode,
    Goxlr,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Features {
    pub pads: bool,
    pub recorder: bool,
    pub captures: bool,
    pub computer: bool,
    pub device_settings: bool,
    pub guide: bool,
    pub effects: bool,
    /// Its pages are filled from rows that the application writes, instead of being its own.
    pub described: bool,
}

impl Kind {
    pub fn family(self) -> Family {
        match self {
            Kind::Vacant | Kind::ProII | Kind::Duo => Family::Rode,
            Kind::Goxlr | Kind::GoxlrMini => Family::Goxlr,
        }
    }

    /// The name of the model; empty while there is no console.
    pub fn name(self) -> &'static str {
        match self {
            Kind::Vacant => "",
            Kind::ProII => Model::ProII.name(),
            Kind::Duo => Model::Duo.name(),
            Kind::Goxlr => "GoXLR",
            Kind::GoxlrMini => "GoXLR Mini",
        }
    }

    /// A window with no console offers what it does for a Pro II.
    pub fn features(self) -> Features {
        match self.family() {
            Family::Rode => Features {
                pads: true,
                recorder: true,
                captures: true,
                computer: true,
                device_settings: true,
                guide: true,
                effects: false,
                described: false,
            },
            Family::Goxlr => Features {
                pads: self == Kind::Goxlr,
                effects: self == Kind::Goxlr,
                described: true,
                ..Features::default()
            },
        }
    }

    /// The kind of a RØDE console from the name of its model; empty while there is none.
    pub fn of_rode(model: &str) -> Kind {
        if model.is_empty() {
            Kind::Vacant
        } else if model == Model::Duo.name() {
            Kind::Duo
        } else {
            Kind::ProII
        }
    }
}

/// Tells a window what the mixer it holds can do.
pub fn show(ui: &AppWindow, kind: Kind) {
    let (mixer, has) = (ui.global::<Mixer>(), kind.features());
    mixer.set_kind(match kind {
        Kind::Vacant => MixerKind::Vacant,
        Kind::ProII => MixerKind::ProIi,
        Kind::Duo => MixerKind::Duo,
        Kind::Goxlr => MixerKind::Goxlr,
        Kind::GoxlrMini => MixerKind::GoxlrMini,
    });
    mixer.set_described(has.described);
    mixer.set_pads(has.pads);
    mixer.set_recorder(has.recorder);
    mixer.set_captures(has.captures);
    mixer.set_computer(has.computer);
    mixer.set_device_settings(has.device_settings);
    mixer.set_guide(has.guide);
    mixer.set_effects(has.effects);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_kind_has_its_features() {
        let rode = Kind::Vacant.features();
        assert!(rode.pads && rode.recorder && rode.captures && rode.computer);
        assert!(rode.device_settings && rode.guide && !rode.effects && !rode.described);
        for kind in [Kind::ProII, Kind::Duo] {
            assert_eq!((kind.family(), kind.features()), (Family::Rode, rode), "{kind:?}");
        }
        let full = Features { pads: true, effects: true, described: true, ..Features::default() };
        let mini = Features { described: true, ..Features::default() };
        assert_eq!((Kind::Goxlr.family(), Kind::Goxlr.features()), (Family::Goxlr, full));
        assert_eq!((Kind::GoxlrMini.family(), Kind::GoxlrMini.features()), (Family::Goxlr, mini));
    }

    #[test]
    fn a_rode_console_is_told_from_its_model() {
        assert_eq!(Kind::of_rode(""), Kind::Vacant);
        assert_eq!(Kind::of_rode(Model::ProII.name()), Kind::ProII);
        assert_eq!(Kind::of_rode(Model::Duo.name()), Kind::Duo);
        assert_eq!(Kind::of_rode("Some new console"), Kind::ProII);
    }
}
