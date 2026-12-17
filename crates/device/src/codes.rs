//! Coded values: how sure a meaning is, and the macro behind every enum that maps a stored code
//! to a name.
//!
//! Every coded enum has an `Unknown(i64)` variant, so a code added by a newer firmware is kept
//! and written back unchanged, never refused and never a panic.

use openstentor_i18n::tr_noop;
use openstentor_protocol::{Node, Value};

/// What a code this version does not know is called.
pub(crate) const UNKNOWN_CODE: &str = tr_noop!("Unknown");

/// How well a fact is established, in the sense of `docs/protocol/values.md`.
///
/// Ordered from the weakest to the strongest, so `certainty >= Certainty::Decoded` means "safe to
/// present as a fact".
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Certainty {
    /// No usable evidence.
    #[default]
    Unknown,
    /// Best reading of the evidence, not proven.
    Likely,
    /// Established by study, not yet seen on a console.
    Decoded,
    /// Observed on a real console or in a capture of its traffic.
    Confirmed,
}

impl Certainty {
    /// Decoded or confirmed: the meaning can be shown without a qualifier.
    pub fn is_established(self) -> bool {
        self >= Certainty::Decoded
    }

    /// Stable lower-case name, for logs and the test book.
    pub fn name(self) -> &'static str {
        match self {
            Certainty::Unknown => "unknown",
            Certainty::Likely => "likely",
            Certainty::Decoded => "decoded",
            Certainty::Confirmed => "confirmed",
        }
    }
}

/// A value stored as an integer code.
pub trait Coded: Copy + Sized + 'static {
    fn from_code(code: i64) -> Self;
    fn code(self) -> i64;
    /// Short name, in English: the key of the catalogues, the command line and the API.
    fn label(self) -> &'static str;
    /// [`Coded::label`] in the language of the person, for the screen.
    fn shown(self) -> String;
    fn certainty(self) -> Certainty;
    /// Every code with a name, in code order.
    fn known() -> &'static [Self];

    fn is_known(self) -> bool {
        Self::known().iter().any(|k| k.code() == self.code())
    }

    /// Reads the code stored in `key` of `node`.
    fn read(node: &Node, key: &str) -> Option<Self> {
        node.prop(key)?.as_i64().map(Self::from_code)
    }

    /// The value to write, as the console stores it.
    fn value(self) -> Value {
        Value::Int(self.code().clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32)
    }
}

/// Declares an enum of coded values.
///
/// Each line is `code => Variant, "label", Certainty;`. The macro adds `Unknown(i64)`,
/// `from_code`, `code`, `label`, `certainty`, `KNOWN` and the [`Coded`] implementation.
macro_rules! coded_enum {
    (
        $(#[$meta:meta])*
        $vis:vis enum $name:ident {
            $( $(#[$vmeta:meta])* $code:literal => $variant:ident, $label:expr, $certainty:ident; )+
        }
    ) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        $vis enum $name {
            $( $(#[$vmeta])* $variant, )+
            /// A code this version does not know. Kept as it is.
            Unknown(i64),
        }

        impl $name {
            /// Every named code, in declaration order.
            pub const KNOWN: &'static [$name] = &[ $( $name::$variant, )+ ];

            pub fn from_code(code: i64) -> Self {
                match code {
                    $( $code => $name::$variant, )+
                    other => $name::Unknown(other),
                }
            }

            pub fn code(self) -> i64 {
                match self {
                    $( $name::$variant => $code, )+
                    $name::Unknown(code) => code,
                }
            }

            pub fn label(self) -> &'static str {
                match self {
                    $( $name::$variant => $label, )+
                    $name::Unknown(_) => $crate::codes::UNKNOWN_CODE,
                }
            }

            /// The label in the language of the person, for the screen.
            pub fn shown(self) -> String {
                ::openstentor_i18n::translate("", self.label())
            }

            pub fn certainty(self) -> $crate::codes::Certainty {
                match self {
                    $( $name::$variant => $crate::codes::Certainty::$certainty, )+
                    $name::Unknown(_) => $crate::codes::Certainty::Unknown,
                }
            }
        }

        impl $crate::codes::Coded for $name {
            fn from_code(code: i64) -> Self {
                $name::from_code(code)
            }
            fn code(self) -> i64 {
                $name::code(self)
            }
            fn label(self) -> &'static str {
                $name::label(self)
            }
            fn shown(self) -> String {
                $name::shown(self)
            }
            fn certainty(self) -> $crate::codes::Certainty {
                $name::certainty(self)
            }
            fn known() -> &'static [Self] {
                $name::KNOWN
            }
        }
    };
}

pub(crate) use coded_enum;

#[cfg(test)]
mod tests {
    use super::*;

    coded_enum! {
        enum Sample {
            -1 => Nothing, "Nothing", Confirmed;
            0 => Zero, "Zero", Decoded;
            5 => Five, "Five", Likely;
        }
    }

    #[test]
    fn codes_round_trip_and_keep_the_unknown() {
        for k in Sample::KNOWN {
            assert_eq!(Sample::from_code(k.code()), *k);
        }
        assert_eq!(Sample::from_code(9), Sample::Unknown(9));
        assert_eq!(Sample::Unknown(9).code(), 9);
        assert_eq!(Sample::Unknown(9).label(), "Unknown");
        assert_eq!(Sample::Unknown(9).certainty(), Certainty::Unknown);
        assert_eq!(Sample::from_code(i64::MIN).code(), i64::MIN);
        assert_eq!(Sample::Five.value(), Value::Int(5));
        assert_eq!(Sample::Unknown(i64::MAX).value(), Value::Int(i32::MAX));
    }

    #[test]
    fn certainty_is_ordered() {
        assert!(Certainty::Confirmed.is_established());
        assert!(Certainty::Decoded.is_established());
        assert!(!Certainty::Likely.is_established());
        assert!(Certainty::Unknown < Certainty::Likely);
    }

    #[test]
    fn enums_read_from_nodes() {
        let mut node = Node::new("X");
        node.set("k", Value::Int(5));
        assert_eq!(Sample::read(&node, "k"), Some(Sample::Five));
        assert_eq!(Sample::read(&node, "missing"), None);
    }
}
