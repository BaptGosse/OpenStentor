//! A keyboard shortcut as a person writes it ("Ctrl+Shift+M"), read from the keys the interface
//! heard and turned into the key symbols a desktop wants.
//!
//! What is kept and sent to the desktop is [`Chord::text`], always in English; [`Chord::shown`]
//! gives the words of the keys in the language of the program, for the screen.

use openstentor_i18n::{tr_noop, translate};

/// Named keys: the words of the shortcut and the X11 key symbol each one stands for.
const NAMED: [(&str, i32); 16] = [
    (tr_noop!("key" => "Space"), 0x20),
    (tr_noop!("key" => "Enter"), 0xff0d),
    (tr_noop!("key" => "Tab"), 0xff09),
    (tr_noop!("key" => "Escape"), 0xff1b),
    (tr_noop!("key" => "Backspace"), 0xff08),
    (tr_noop!("key" => "Delete"), 0xffff),
    (tr_noop!("key" => "Insert"), 0xff63),
    (tr_noop!("key" => "Home"), 0xff50),
    (tr_noop!("key" => "End"), 0xff57),
    (tr_noop!("key" => "Page Up"), 0xff55),
    (tr_noop!("key" => "Page Down"), 0xff56),
    (tr_noop!("key" => "Left"), 0xff51),
    (tr_noop!("key" => "Up"), 0xff52),
    (tr_noop!("key" => "Right"), 0xff53),
    (tr_noop!("key" => "Down"), 0xff54),
    (tr_noop!("key" => "Menu"), 0xff67),
];

/// Named keys that are rarely used.
const RARE: [(&str, i32); 3] = [
    (tr_noop!("key" => "Pause"), 0xff13),
    (tr_noop!("key" => "Scroll Lock"), 0xff14),
    (tr_noop!("key" => "Print Screen"), 0xff61),
];

const FIRST_FUNCTION: i32 = 0xffbe;
const FUNCTION_KEYS: u8 = 24;

const CONTROL: i32 = 0xffe3;
const SHIFT: i32 = 0xffe1;
const ALT: i32 = 0xffe9;
const SUPER: i32 = 0xffeb;

/// The characters the interface gives for keys that print nothing.
const SLINT_KEYS: [(char, &str); 12] = [
    ('\u{8}', "Backspace"),
    ('\u{9}', "Tab"),
    ('\n', "Enter"),
    ('\r', "Enter"),
    ('\u{1b}', "Escape"),
    ('\u{7f}', "Delete"),
    ('\u{f700}', "Up"),
    ('\u{f701}', "Down"),
    ('\u{f702}', "Left"),
    ('\u{f703}', "Right"),
    ('\u{f727}', "Insert"),
    ('\u{f735}', "Menu"),
];

const SLINT_NAVIGATION: [(char, &str); 7] = [
    ('\u{f729}', "Home"),
    ('\u{f72b}', "End"),
    ('\u{f72c}', "Page Up"),
    ('\u{f72d}', "Page Down"),
    ('\u{f72f}', "Scroll Lock"),
    ('\u{f730}', "Pause"),
    ('\u{f731}', "Print Screen"),
];

const SLINT_FIRST_FUNCTION: u32 = 0xf704;
const SLINT_BACKTAB: char = '\u{19}';

/// Which of the four modifier keys are held.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Modifiers {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub meta: bool,
}

/// The key that is not a modifier.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Key {
    /// A letter, a digit or a sign, as typed: letters are kept in lower case.
    Char(char),
    /// A key that has a name, such as "Enter" or "F5".
    Named(String),
}

/// A shortcut: modifiers and one key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chord {
    pub modifiers: Modifiers,
    pub key: Key,
}

/// What can be wrong with the text of a shortcut.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Problem {
    Empty,
    /// There is no key besides the modifiers.
    OnlyModifiers,
    /// This word is no key.
    Unknown(String),
}

fn named_symbol(name: &str) -> Option<(&'static str, i32)> {
    if let Some(&(word, sym)) =
        NAMED.iter().chain(RARE.iter()).find(|(word, _)| word.eq_ignore_ascii_case(name))
    {
        return Some((word, sym));
    }
    let number: u8 = name.strip_prefix(['F', 'f'])?.parse().ok()?;
    (1..=FUNCTION_KEYS)
        .contains(&number)
        .then(|| (function_name(number), FIRST_FUNCTION + i32::from(number) - 1))
}

fn function_name(number: u8) -> &'static str {
    const NAMES: [&str; 24] = [
        "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12", "F13", "F14", "F15",
        "F16", "F17", "F18", "F19", "F20", "F21", "F22", "F23", "F24",
    ];
    NAMES[usize::from(number - 1)]
}

impl Chord {
    /// Reads "Ctrl+Alt+F5", "Shift+A" or "Space"; the case and the order of the modifiers do not
    /// matter.
    pub fn parse(text: &str) -> Result<Chord, Problem> {
        let text = text.trim();
        if text.is_empty() {
            return Err(Problem::Empty);
        }
        let (head, last) = if text == "+" {
            ("", "+")
        } else if let Some(head) = text.strip_suffix("++") {
            (head, "+")
        } else {
            text.rsplit_once('+').unwrap_or(("", text))
        };
        let mut modifiers = Modifiers::default();
        for word in head.split('+').map(str::trim).filter(|w| !w.is_empty()) {
            match word.to_lowercase().as_str() {
                "ctrl" | "control" => modifiers.ctrl = true,
                "alt" => modifiers.alt = true,
                "shift" => modifiers.shift = true,
                "super" | "meta" | "win" | "cmd" => modifiers.meta = true,
                _ => return Err(Problem::Unknown(word.to_string())),
            }
        }
        let last = last.trim();
        if last.is_empty() {
            return Err(Problem::OnlyModifiers);
        }
        let key = match named_symbol(last) {
            Some((name, _)) => Key::Named(name.to_string()),
            None => {
                let mut chars = last.chars();
                match (chars.next(), chars.next()) {
                    (Some(c), None) if !c.is_control() => Key::Char(c.to_lowercase().next().unwrap_or(c)),
                    _ => return Err(Problem::Unknown(last.to_string())),
                }
            }
        };
        Ok(Chord { modifiers, key })
    }

    /// The shortcut as it is shown and kept.
    pub fn text(&self) -> String {
        let mut words: Vec<String> = Vec::new();
        let m = self.modifiers;
        for (on, word) in [(m.ctrl, "Ctrl"), (m.alt, "Alt"), (m.shift, "Shift"), (m.meta, "Super")] {
            if on {
                words.push(word.to_string());
            }
        }
        words.push(match &self.key {
            Key::Char(c) => c.to_uppercase().collect(),
            Key::Named(name) => name.clone(),
        });
        words.join("+")
    }

    /// The shortcut as a person reads it, with the names of the keys in the language in force.
    pub fn shown(&self) -> String {
        let word = |name: &str| translate("key", name);
        let m = self.modifiers;
        let mut words: Vec<String> = [
            (m.ctrl, tr_noop!("key" => "Ctrl")),
            (m.alt, tr_noop!("key" => "Alt")),
            (m.shift, tr_noop!("key" => "Shift")),
            (m.meta, tr_noop!("key" => "Super")),
        ]
        .into_iter()
        .filter(|(on, _)| *on)
        .map(|(_, name)| word(name))
        .collect();
        words.push(match &self.key {
            Key::Char(c) => c.to_uppercase().collect(),
            Key::Named(name) => word(name),
        });
        words.join("+")
    }

    /// Whether the shortcut can be global without taking a key from every program: it holds Ctrl, Alt or
    /// Super, or it is a function key or one of the keys no text is typed with.
    pub fn is_global_safe(&self) -> bool {
        let m = self.modifiers;
        if m.ctrl || m.alt || m.meta {
            return true;
        }
        match &self.key {
            Key::Char(_) => false,
            Key::Named(name) => {
                RARE.iter().any(|(word, _)| word == name)
                    || name.strip_prefix('F').is_some_and(|n| n.parse::<u8>().is_ok())
            }
        }
    }

    /// The key symbol of the key itself.
    pub fn key_symbol(&self) -> i32 {
        match &self.key {
            Key::Char(c) => symbol_of(*c),
            Key::Named(name) => named_symbol(name).map_or(0, |(_, sym)| sym),
        }
    }

    /// The symbols of the modifiers that are held, in the order they are pressed.
    pub fn modifier_symbols(&self) -> Vec<i32> {
        let m = self.modifiers;
        [(m.ctrl, CONTROL), (m.alt, ALT), (m.shift, SHIFT), (m.meta, SUPER)]
            .into_iter()
            .filter_map(|(on, sym)| on.then_some(sym))
            .collect()
    }

    /// The key symbols to press, in order, and then to release in the opposite order.
    pub fn sequence(&self) -> Vec<i32> {
        let mut all = self.modifier_symbols();
        all.push(self.key_symbol());
        all
    }

    /// The shortcut the interface heard: the text of the key and the modifiers held. `None` for
    /// a modifier alone, which is not a shortcut yet, and for a key that prints nothing and has no name.
    pub fn from_event(text: &str, modifiers: Modifiers) -> Option<Chord> {
        let mut chars = text.chars();
        let (first, rest) = (chars.next()?, chars.next());
        if rest.is_some() {
            return None;
        }
        let mut modifiers = modifiers;
        if (0x10..=0x18).contains(&u32::from(first)) {
            return None;
        }
        if first == SLINT_BACKTAB {
            modifiers.shift = true;
            return Some(Chord { modifiers, key: Key::Named("Tab".into()) });
        }
        let named = SLINT_KEYS
            .iter()
            .chain(SLINT_NAVIGATION.iter())
            .find(|(c, _)| *c == first)
            .map(|(_, name)| (*name).to_string())
            .or_else(|| {
                let code = u32::from(first);
                (SLINT_FIRST_FUNCTION..SLINT_FIRST_FUNCTION + u32::from(FUNCTION_KEYS))
                    .contains(&code)
                    .then(|| function_name((code - SLINT_FIRST_FUNCTION + 1) as u8).to_string())
            })
            .or_else(|| (first == ' ').then(|| "Space".to_string()));
        if let Some(name) = named {
            return Some(Chord { modifiers, key: Key::Named(name) });
        }
        if first.is_control() || (0xf700..=0xf8ff).contains(&u32::from(first)) {
            return None;
        }
        Some(Chord { modifiers, key: Key::Char(first.to_lowercase().next().unwrap_or(first)) })
    }
}

/// The X11 key symbol of a character: the character itself in Latin-1, a Unicode offset beyond.
fn symbol_of(c: char) -> i32 {
    let code = u32::from(c);
    if (0x20..=0x7e).contains(&code) || (0xa0..=0xff).contains(&code) {
        code as i32
    } else {
        (0x0100_0000 + code) as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn held(ctrl: bool, alt: bool, shift: bool, meta: bool) -> Modifiers {
        Modifiers { ctrl, alt, shift, meta }
    }

    #[test]
    fn a_shortcut_is_read_whatever_the_case_or_the_order() {
        let a = Chord::parse("shift+CTRL+m").expect("parse");
        assert_eq!(a.text(), "Ctrl+Shift+M");
        assert_eq!(a, Chord::parse("Ctrl+Shift+M").expect("parse"));
        assert_eq!(Chord::parse("f5").expect("f5").text(), "F5");
        assert_eq!(Chord::parse("alt + page down").expect("alt").text(), "Alt+Page Down");
    }

    #[test]
    fn the_plus_sign_can_be_the_key() {
        assert_eq!(Chord::parse("Ctrl++").expect("plus").key, Key::Char('+'));
        assert_eq!(Chord::parse("+").expect("plus").key, Key::Char('+'));
    }

    #[test]
    fn wrong_texts_say_what_is_wrong() {
        assert_eq!(Chord::parse("  "), Err(Problem::Empty));
        assert_eq!(Chord::parse("Ctrl+"), Err(Problem::OnlyModifiers));
        assert_eq!(Chord::parse("Hyper+A"), Err(Problem::Unknown("Hyper".into())));
        assert_eq!(Chord::parse("Ctrl+Banana"), Err(Problem::Unknown("Banana".into())));
        assert_eq!(Chord::parse("F25"), Err(Problem::Unknown("F25".into())));
    }

    #[test]
    fn symbols_follow_the_x11_tables() {
        assert_eq!(Chord::parse("a").expect("a").key_symbol(), 0x61);
        assert_eq!(Chord::parse("Enter").expect("enter").key_symbol(), 0xff0d);
        assert_eq!(Chord::parse("F1").expect("f1").key_symbol(), 0xffbe);
        assert_eq!(Chord::parse("F12").expect("f12").key_symbol(), 0xffc9);
        assert_eq!(Chord::parse("Space").expect("space").key_symbol(), 0x20);
        assert_eq!(Chord::parse("\u{20ac}").expect("euro").key_symbol(), 0x0100_20ac);
        assert_eq!(Chord::parse("\u{e9}").expect("e acute").key_symbol(), 0xe9);
    }

    #[test]
    fn a_global_shortcut_never_takes_a_plain_key() {
        let safe = |text: &str| Chord::parse(text).expect("parse").is_global_safe();
        assert!(safe("Ctrl+Alt+R"));
        assert!(safe("Super+1"));
        assert!(safe("F9"));
        assert!(safe("Shift+F9"));
        assert!(safe("Pause"));
        assert!(!safe("R"));
        assert!(!safe("Shift+R"));
        assert!(!safe("Space"));
        assert!(!safe("Enter"));
    }

    #[test]
    fn the_sequence_holds_modifiers_before_the_key() {
        let chord = Chord::parse("Ctrl+Alt+Shift+Super+x").expect("parse");
        assert_eq!(chord.sequence(), vec![0xffe3, 0xffe9, 0xffe1, 0xffeb, 0x78]);
        assert_eq!(Chord::parse("x").expect("x").sequence(), vec![0x78]);
    }

    #[test]
    fn what_the_interface_hears_becomes_a_shortcut() {
        let chord = Chord::from_event("M", held(true, false, true, false)).expect("chord");
        assert_eq!(chord.text(), "Ctrl+Shift+M");
        assert_eq!(Chord::from_event("\u{f708}", held(false, false, false, false)).expect("f5").text(), "F5");
        assert_eq!(
            Chord::from_event(" ", held(false, true, false, false)).expect("space").text(),
            "Alt+Space"
        );
        assert_eq!(Chord::from_event("\n", held(false, false, false, false)).expect("enter").text(), "Enter");
        assert_eq!(
            Chord::from_event("\u{19}", held(false, false, false, false)).expect("backtab").text(),
            "Shift+Tab"
        );
        assert_eq!(
            Chord::from_event("\u{f72c}", held(true, false, false, false)).expect("page").text(),
            "Ctrl+Page Up"
        );
    }

    #[test]
    fn the_screen_shows_the_words_of_the_language_and_the_text_stays_english() {
        let chord = Chord::parse("ctrl+page down").expect("parse");
        assert_eq!(chord.text(), "Ctrl+Page Down");
        assert_eq!(chord.shown(), "Ctrl+Page Down");
    }

    #[test]
    fn a_modifier_alone_is_not_a_shortcut() {
        for text in ["\u{10}", "\u{11}", "\u{12}", "\u{13}", "\u{14}", "\u{17}"] {
            assert_eq!(Chord::from_event(text, Modifiers::default()), None, "{text:?}");
        }
        assert_eq!(Chord::from_event("", Modifiers::default()), None);
        assert_eq!(Chord::from_event("\u{f8ff}", Modifiers::default()), None);
    }

    #[test]
    fn a_shortcut_survives_being_written_and_read() {
        for text in ["Ctrl+Shift+M", "F24", "Super+Left", "Alt+Print Screen", "9", "Ctrl+Space"] {
            let chord = Chord::parse(text).expect("parse");
            assert_eq!(chord.text(), text);
            assert_eq!(Chord::parse(&chord.text()).expect("again"), chord);
        }
    }
}
