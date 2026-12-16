//! What the connected console has: its model and how many faders, inputs, headphone outputs and
//! pads. Derived from the state tree, so a Duo (fewer faders, pads and headphones) is handled by
//! the same code as a Pro II, and a model this version does not know still gets a usable layout.

use openstentor_protocol::Node;

use crate::codes::{Certainty, coded_enum};

coded_enum! {
    /// `SYSTEM.boardType`.
    pub enum Model {
        0 => ProII, "RØDECaster Pro II", Confirmed;
        1 => Duo, "RØDECaster Duo", Confirmed;
    }
}

/// Faders a console has when its model is not known: the three virtual ones are always there.
const VIRTUAL_FADERS_UNKNOWN: usize = 3;

/// Output numbering is the same on every model (see `docs/protocol/values.md`, section 3.1).
pub const HEADPHONE_OUTPUTS: usize = 4;

impl Model {
    /// Faders with a slider; the following ones are virtual.
    pub fn physical_faders(self) -> Option<usize> {
        match self {
            Model::ProII => Some(6),
            Model::Duo => Some(4),
            Model::Unknown(_) => None,
        }
    }

    /// Faders without a slider: virtual faders, after the physical ones. Both models have nine
    /// faders in the state tree (the Duo's fifth to ninth are virtual).
    pub fn virtual_faders(self) -> Option<usize> {
        match self {
            Model::ProII => Some(3),
            Model::Duo => Some(5),
            Model::Unknown(_) => None,
        }
    }

    /// Combo inputs on the rear panel. On a Duo the second one is the headset input.
    pub fn combo_inputs(self) -> usize {
        match self {
            Model::Duo => 2,
            _ => 4,
        }
    }

    pub fn headphones(self) -> usize {
        match self {
            Model::Duo => 2,
            _ => 4,
        }
    }

    pub fn pads_per_bank(self) -> usize {
        match self {
            Model::Duo => 6,
            _ => 8,
        }
    }

    pub fn banks(self) -> usize {
        8
    }

    /// Pads the user can fill: the rest are the factory video pads.
    pub fn user_pads(self) -> usize {
        match self {
            Model::Duo => 42,
            _ => 56,
        }
    }

    /// On a Duo, the type of microphone also sets the phantom power.
    pub fn type_sets_phantom(self) -> bool {
        self == Model::Duo
    }
}

/// Counts read from the tree, with the model's figures where the tree does not tell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    pub model: Model,
    /// How sure the figures are: confirmed for a known model, likely for the others.
    pub certainty: Certainty,
    pub physical_faders: usize,
    pub virtual_faders: usize,
    pub channels: usize,
    pub combo_inputs: usize,
    pub headphones: usize,
    pub pads_per_bank: usize,
    pub banks: usize,
    /// `INPUTSOURCE` nodes.
    pub sources: usize,
    /// `MIX` nodes per source; 0 when the tree does not divide evenly.
    pub outputs: usize,
}

impl Layout {
    /// The layout of the console whose state is `tree`.
    pub fn of(tree: &Node) -> Layout {
        let model = tree
            .children_named("SYSTEM")
            .next()
            .and_then(|(_, system)| <Model as crate::codes::Coded>::read(system, "boardType"))
            .unwrap_or(Model::Unknown(-1));
        let faders = tree.find("PHYSICALINTERFACE").map_or(0, |(_, p)| p.children_named("FADER").count());
        let physical = match model.physical_faders() {
            Some(n) => n.min(faders),
            None => faders.saturating_sub(VIRTUAL_FADERS_UNKNOWN),
        };
        let headphones = match (model, tree.children_named("HEADPHONE").count()) {
            (Model::ProII | Model::Duo, _) | (_, 0) => model.headphones(),
            (_, n) => n.min(HEADPHONE_OUTPUTS),
        };
        let sources = tree.children_named("INPUTSOURCE").count();
        let mixes = tree.children_named("MIX").count();
        let outputs = match mixes.checked_div(sources) {
            Some(n) if n * sources == mixes => n,
            _ => 0,
        };
        Layout {
            model,
            certainty: if model.certainty() == Certainty::Unknown {
                Certainty::Likely
            } else {
                Certainty::Confirmed
            },
            physical_faders: physical,
            virtual_faders: faders - physical,
            channels: tree.children_named("CHANNEL").count(),
            combo_inputs: model.combo_inputs(),
            headphones,
            pads_per_bank: model.pads_per_bank(),
            banks: model.banks(),
            sources,
            outputs,
        }
    }

    pub fn faders(&self) -> usize {
        self.physical_faders + self.virtual_faders
    }

    /// Whether strip `index` is a virtual fader.
    pub fn is_virtual(&self, index: usize) -> bool {
        index >= self.physical_faders
    }

    /// Whether the console has something behind output `index`: headphone outputs the model does
    /// not have keep their number but lead nowhere.
    pub fn has_output(&self, index: usize) -> bool {
        index < self.outputs && (index >= HEADPHONE_OUTPUTS || index < self.headphones)
    }

    pub fn pads(&self) -> usize {
        self.pads_per_bank * self.banks
    }
}

#[cfg(test)]
mod tests {
    use openstentor_protocol::Value;

    use super::*;

    fn tree(board: Option<i32>, faders: usize, headphones: usize) -> Node {
        let mut root = Node::new("Rodecaster");
        let mut panel = Node::new("PHYSICALINTERFACE");
        for _ in 0..faders {
            panel.children.push(Node::new("FADER"));
        }
        root.children.push(panel);
        let mut system = Node::new("SYSTEM");
        if let Some(board) = board {
            system.set("boardType", Value::Int(board));
        }
        root.children.push(system);
        for _ in 0..headphones {
            root.children.push(Node::new("HEADPHONE"));
        }
        for _ in 0..10 {
            root.children.push(Node::new("CHANNEL"));
        }
        for _ in 0..2 {
            root.children.push(Node::new("INPUTSOURCE"));
        }
        for _ in 0..26 {
            root.children.push(Node::new("MIX"));
        }
        root
    }

    #[test]
    fn a_pro_ii_has_six_sliders_and_four_headphones() {
        let layout = Layout::of(&tree(Some(0), 9, 4));
        assert_eq!(layout.model, Model::ProII);
        assert_eq!((layout.physical_faders, layout.virtual_faders), (6, 3));
        assert_eq!((layout.headphones, layout.pads_per_bank, layout.combo_inputs), (4, 8, 4));
        assert_eq!((layout.channels, layout.sources, layout.outputs), (10, 2, 13));
        assert!(layout.is_virtual(6) && !layout.is_virtual(5));
        assert_eq!(layout.certainty, Certainty::Confirmed);
    }

    #[test]
    fn a_duo_has_fewer_of_everything_and_keeps_the_output_numbering() {
        let layout = Layout::of(&tree(Some(1), 9, 2));
        assert_eq!(layout.model, Model::Duo);
        assert_eq!((layout.physical_faders, layout.virtual_faders), (4, 5));
        assert_eq!((layout.headphones, layout.pads_per_bank, layout.combo_inputs), (2, 6, 2));
        assert_eq!(layout.pads(), 48);
        assert!(layout.has_output(1) && !layout.has_output(2) && !layout.has_output(3));
        assert!(layout.has_output(4) && layout.has_output(12) && !layout.has_output(13));
    }

    #[test]
    fn a_duo_tree_that_keeps_four_headphone_nodes_still_has_two_headphones() {
        let layout = Layout::of(&tree(Some(1), 9, 4));
        assert_eq!(layout.headphones, 2);
        assert!(layout.has_output(1) && !layout.has_output(2));
        assert_eq!(Layout::of(&tree(Some(0), 9, 2)).headphones, 4, "the model decides, not the node count");
    }

    #[test]
    fn each_model_has_nine_faders() {
        for model in [Model::ProII, Model::Duo] {
            assert_eq!(model.physical_faders().zip(model.virtual_faders()).map(|(p, v)| p + v), Some(9));
        }
        assert_eq!(Model::Unknown(3).virtual_faders(), None);
    }

    #[test]
    fn an_unknown_model_still_gets_a_layout() {
        let layout = Layout::of(&tree(Some(7), 9, 0));
        assert_eq!(layout.model, Model::Unknown(7));
        assert_eq!(layout.certainty, Certainty::Likely);
        assert_eq!((layout.physical_faders, layout.virtual_faders), (6, 3));
        assert_eq!(layout.headphones, 4);
        let bare = Layout::of(&Node::new("Rodecaster"));
        assert_eq!((bare.faders(), bare.channels, bare.outputs), (0, 0, 0));
        assert_eq!(Model::from_code(1).label(), "RØDECaster Duo");
    }

    #[test]
    fn fewer_nodes_than_the_model_says_are_tolerated() {
        let layout = Layout::of(&tree(Some(0), 4, 4));
        assert_eq!((layout.physical_faders, layout.virtual_faders), (4, 0));
    }
}
