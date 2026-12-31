//! The languages of OpenStentor and the texts that Rust makes.
//!
//! The interface is translated by Slint from the catalogues in `translations/`; the sentences made
//! in Rust (messages, errors, advice, the tray) come from the same catalogues, through [`tr!`] and
//! [`trn!`]. English is the source: a text that a catalogue does not translate is shown in English.
//!
//! | Item | Role |
//! |------|------|
//! | [`tr!`], [`trn!`] | a text now, with named arguments; a text with plural forms |
//! | [`tr_noop!`] | marks a text kept in a table, to translate later with [`translate`] |
//! | [`set`], [`current`], [`system`] | the language of the program |
//! | [`decimal`], [`date_time`] | numbers and dates in the habit of the language |

mod catalogue;

use std::cell::Cell;
use std::fmt::{Display, Write as _};
use std::sync::{Arc, PoisonError, RwLock};

pub use catalogue::Catalogue;

/// A text now, in the language in force. Arguments are named: `tr!("Copied {name}", name = x)`.
/// A context tells apart two uses of the same English words: `tr!("button" => "Open")`.
#[macro_export]
macro_rules! tr {
    ($context:literal => $text:literal $(, $name:ident = $value:expr)* $(,)?) => {
        $crate::fill(
            &$crate::translate($context, $text),
            &[$((stringify!($name), &$value as &dyn ::std::fmt::Display)),*],
        )
    };
    ($text:literal $(, $name:ident = $value:expr)* $(,)?) => {
        $crate::tr!("" => $text $(, $name = $value)*)
    };
}

/// A text with a singular and a plural form, for the count `n`, which `{n}` stands for:
/// `trn!("{n} file", "{n} files", count)`. Other arguments are named as in [`tr!`].
#[macro_export]
macro_rules! trn {
    ($one:literal, $other:literal, $n:expr $(, $name:ident = $value:expr)* $(,)?) => {{
        let n = ($n) as u64;
        $crate::fill(
            &$crate::translate_plural("", $one, $other, n),
            &[("n", &n as &dyn ::std::fmt::Display) $(, (stringify!($name), &$value as &dyn ::std::fmt::Display))*],
        )
    }};
}

/// Marks a text that stays in a table or a constant, and gives it back as it is. The text is
/// translated where it is shown, with [`translate`] (`translate("", text)`).
#[macro_export]
macro_rules! tr_noop {
    ($context:literal => $text:literal) => {
        $text
    };
    ($text:literal) => {
        $text
    };
}

/// A language offered to the user.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Language {
    /// The code of the folder in `translations/`, and of `--language`.
    pub code: &'static str,
    /// Its name in itself.
    pub name: &'static str,
}

/// English first, as the source, then the others in the order of the settings.
pub const LANGUAGES: [Language; 9] = [
    Language { code: "en", name: "English" },
    Language { code: "fr", name: "Français" },
    Language { code: "de", name: "Deutsch" },
    Language { code: "nl", name: "Nederlands" },
    Language { code: "it", name: "Italiano" },
    Language { code: "es", name: "Español" },
    Language { code: "zh", name: "简体中文" },
    Language { code: "ru", name: "Русский" },
    Language { code: "da", name: "Dansk" },
];

pub const ENGLISH: &str = "en";

/// The language made of English with longer words and accents, to see what does not fit. It is not
/// offered in the settings.
pub const PSEUDO: &str = "qps";

/// The Rust part of each catalogue, which `build.rs` cuts out of `translations/`.
const SOURCES: [(&str, &str); 9] = [
    ("fr", include_str!(concat!(env!("OUT_DIR"), "/fr.po"))),
    ("de", include_str!(concat!(env!("OUT_DIR"), "/de.po"))),
    ("nl", include_str!(concat!(env!("OUT_DIR"), "/nl.po"))),
    ("it", include_str!(concat!(env!("OUT_DIR"), "/it.po"))),
    ("es", include_str!(concat!(env!("OUT_DIR"), "/es.po"))),
    ("zh", include_str!(concat!(env!("OUT_DIR"), "/zh.po"))),
    ("ru", include_str!(concat!(env!("OUT_DIR"), "/ru.po"))),
    ("da", include_str!(concat!(env!("OUT_DIR"), "/da.po"))),
    (PSEUDO, include_str!(concat!(env!("OUT_DIR"), "/qps.po"))),
];

struct Active {
    code: &'static str,
    catalogue: Catalogue,
}

static ACTIVE: RwLock<Option<Arc<Active>>> = RwLock::new(None);

/// The code of a language of the program for a language tag such as `fr-FR`, `zh-Hans-CN` or
/// `ru_RU.UTF-8`; `None` for one that is not translated and for `C` and `POSIX`. Every Chinese is
/// the simplified one.
pub fn from_tag(tag: &str) -> Option<&'static str> {
    let primary = tag.split(['-', '_', '.', '@', ':']).next().unwrap_or_default().trim().to_ascii_lowercase();
    LANGUAGES.iter().map(|l| l.code).chain([PSEUDO]).find(|code| *code == primary)
}

/// The first of `tags`, in order of preference, that the program speaks; English when none.
pub fn best<S: AsRef<str>>(tags: impl IntoIterator<Item = S>) -> &'static str {
    tags.into_iter().find_map(|tag| from_tag(tag.as_ref())).unwrap_or(ENGLISH)
}

/// The language the computer asks for. On Linux the environment, in the order `LANGUAGE`, `LC_ALL`,
/// `LC_MESSAGES`, `LANG`; on Windows the preferred display languages; on macOS the preferred
/// languages of the system.
pub fn system() -> &'static str {
    best(sys_locale::get_locales())
}

/// Makes `code` the language of the program: a code, a language tag, or an empty text to follow the
/// computer. Returns the code that is in force; English for a code that is not known.
pub fn set(code: &str) -> &'static str {
    let code = if code.trim().is_empty() { system() } else { from_tag(code).unwrap_or(ENGLISH) };
    let active = SOURCES
        .iter()
        .find(|(c, _)| *c == code)
        .map(|(c, text)| Arc::new(Active { code: c, catalogue: Catalogue::parse(text) }));
    let shown = active.as_ref().map_or(ENGLISH, |a| a.code);
    *ACTIVE.write().unwrap_or_else(PoisonError::into_inner) = active;
    shown
}

/// The code of the language in force.
pub fn current() -> &'static str {
    active().map_or(ENGLISH, |a| a.code)
}

thread_local! {
    static ENGLISH_ONLY: Cell<bool> = const { Cell::new(false) };
}

fn active() -> Option<Arc<Active>> {
    if ENGLISH_ONLY.get() {
        return None;
    }
    ACTIVE.read().unwrap_or_else(PoisonError::into_inner).clone()
}

/// Runs `f` with every text of this thread in English, whatever the language in force: a report that
/// somebody will read elsewhere, to send to the people who maintain the program.
pub fn in_english<T>(f: impl FnOnce() -> T) -> T {
    let before = ENGLISH_ONLY.replace(true);
    let out = f();
    ENGLISH_ONLY.set(before);
    out
}

/// The number of the plural form for `n` in a language, as the `Plural-Forms` header of its
/// catalogue says.
pub fn plural_form(code: &str, n: u64) -> usize {
    match code {
        "zh" => 0,
        "fr" => usize::from(n > 1),
        "ru" => {
            let (units, hundreds) = (n % 10, n % 100);
            if units == 1 && hundreds != 11 {
                0
            } else if (2..=4).contains(&units) && !(10..20).contains(&hundreds) {
                1
            } else {
                2
            }
        }
        _ => usize::from(n != 1),
    }
}

/// `text` in the language in force, or `text` itself.
pub fn translate(context: &str, text: &str) -> String {
    active()
        .and_then(|a| a.catalogue.get(context, text).and_then(|forms| forms.first().cloned()))
        .unwrap_or_else(|| text.to_string())
}

/// The form of a text for `n`, in the language in force; English when it is not translated.
pub fn translate_plural(context: &str, one: &str, other: &str, n: u64) -> String {
    if let Some(a) = active()
        && let Some(forms) = a.catalogue.get(context, one)
        && let Some(form) = forms.get(plural_form(a.code, n)).or_else(|| forms.first())
    {
        return form.clone();
    }
    (if n == 1 { one } else { other }).to_string()
}

/// Puts the arguments in a text: `{name}` becomes the value called `name`, `{{` and `}}` are braces.
/// A name without a value stays as it is.
pub fn fill(template: &str, args: &[(&str, &dyn Display)]) -> String {
    let mut out = String::with_capacity(template.len() + 8);
    let mut rest = template;
    while let Some(i) = rest.find(['{', '}']) {
        out.push_str(&rest[..i]);
        let tail = &rest[i..];
        if let Some(after) = tail.strip_prefix("{{") {
            out.push('{');
            rest = after;
        } else if let Some(after) = tail.strip_prefix("}}") {
            out.push('}');
            rest = after;
        } else if tail.starts_with('{')
            && let Some(end) = tail.find('}')
        {
            let name = &tail[1..end];
            match args.iter().find(|(n, _)| *n == name) {
                Some((_, value)) => {
                    let _ = write!(out, "{value}");
                }
                None => out.push_str(&tail[..=end]),
            }
            rest = &tail[end + 1..];
        } else {
            out.push_str(&tail[..1]);
            rest = &tail[1..];
        }
    }
    out.push_str(rest);
    out
}

/// Items in a sentence: `a`, `a and b`, `a, b and c`.
pub fn list(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [head @ .., last] => tr!("{head} and {last}", head = head.join(", "), last = last),
    }
}

/// The mark of decimals in the language in force.
pub fn decimal_separator() -> char {
    match current() {
        "fr" | "de" | "nl" | "it" | "es" | "ru" | "da" => ',',
        _ => '.',
    }
}

/// A number with `digits` decimals, with the mark of the language: `3,5` in French, `3.5` in English.
pub fn decimal(value: f64, digits: usize) -> String {
    let text = format!("{value:.digits$}");
    match decimal_separator() {
        '.' => text,
        mark => text.replace('.', &mark.to_string()),
    }
}

/// Like [`decimal`], with a plus sign in front of a number that is not negative.
pub fn decimal_signed(value: f64, digits: usize) -> String {
    let text = decimal(value, digits);
    if text.starts_with('-') { text } else { format!("+{text}") }
}

/// The abbreviated months, to translate with the context `month`.
const MONTHS: [&str; 12] = [
    tr_noop!("month" => "Jan"),
    tr_noop!("month" => "Feb"),
    tr_noop!("month" => "Mar"),
    tr_noop!("month" => "Apr"),
    tr_noop!("month" => "May"),
    tr_noop!("month" => "Jun"),
    tr_noop!("month" => "Jul"),
    tr_noop!("month" => "Aug"),
    tr_noop!("month" => "Sep"),
    tr_noop!("month" => "Oct"),
    tr_noop!("month" => "Nov"),
    tr_noop!("month" => "Dec"),
];

fn month_name(month: u32) -> String {
    let name = month.checked_sub(1).and_then(|m| MONTHS.get(m as usize));
    name.map_or_else(String::new, |m| translate("month", m))
}

/// The same where there is little room: without its year in `this_year` (`5 Dec, 14:03`), without its
/// time in another one (`5 Dec 2025`).
pub fn short_date_time(year: i32, month: u32, day: u32, hour: u32, minute: u32, this_year: i32) -> String {
    let month = month_name(month);
    if year == this_year {
        let time = format!("{hour:02}:{minute:02}");
        tr!("date and time" => "{day} {month}, {time}", day = day, month = month, time = time)
    } else {
        tr!("date" => "{day} {month} {year}", day = day, month = month, year = year)
    }
}

/// A date and a time of day, 24 hours, in the order of the language: `5 Dec 2026, 14:03`.
pub fn date_time(year: i32, month: u32, day: u32, hour: u32, minute: u32) -> String {
    let month = month_name(month);
    let time = format!("{hour:02}:{minute:02}");
    tr!("date and time" => "{day} {month} {year}, {time}", day = day, month = month, year = year, time = time)
}

/// A text of a table marked with [`tr_noop!`], in the language in force.
pub fn t(text: &str) -> String {
    translate("", text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tag_names_a_language_of_the_program() {
        assert_eq!(from_tag("fr-FR"), Some("fr"));
        assert_eq!(from_tag("fr_CA.UTF-8"), Some("fr"));
        assert_eq!(from_tag("zh-Hans-CN"), Some("zh"));
        assert_eq!(from_tag("zh_TW"), Some("zh"));
        assert_eq!(from_tag("DE"), Some("de"));
        assert_eq!(from_tag("en-GB"), Some("en"));
        assert_eq!(from_tag("qps"), Some("qps"));
        assert_eq!(from_tag("C"), None);
        assert_eq!(from_tag("POSIX"), None);
        assert_eq!(from_tag("pt-BR"), None);
        assert_eq!(from_tag(""), None);
    }

    #[test]
    fn the_first_language_that_is_spoken_wins() {
        assert_eq!(best(["pt-BR", "ru-RU", "fr"]), "ru");
        assert_eq!(best(["C"]), "en");
        assert_eq!(best(Vec::<String>::new()), "en");
    }

    #[test]
    fn plural_forms_follow_each_language() {
        assert_eq!([0, 1, 2].map(|n| plural_form("en", n)), [1, 0, 1]);
        assert_eq!([0, 1, 2].map(|n| plural_form("fr", n)), [0, 0, 1]);
        assert_eq!([0, 5].map(|n| plural_form("zh", n)), [0, 0]);
        assert_eq!(
            [1, 2, 5, 11, 21, 22, 25, 111, 112].map(|n| plural_form("ru", n)),
            [0, 1, 2, 2, 0, 1, 2, 2, 2]
        );
    }

    #[test]
    fn arguments_take_their_place_by_name() {
        let n = 3;
        assert_eq!(
            fill("{n} of {total} {{done}}", &[("n", &n as &dyn Display), ("total", &"five" as &dyn Display)]),
            "3 of five {done}"
        );
        assert_eq!(fill("{missing} stays", &[]), "{missing} stays");
        assert_eq!(fill("no braces", &[]), "no braces");
        assert_eq!(fill("lone } and {", &[]), "lone } and {");
    }

    #[test]
    fn a_report_can_be_made_in_english() {
        let inside = in_english(|| tr!("Hello"));
        assert_eq!(inside, "Hello");
        assert_eq!(in_english(|| in_english(|| 1) + 1), 2);
    }

    #[test]
    fn the_macros_give_english_when_nothing_is_translated() {
        assert_eq!(tr!("Hello"), "Hello");
        assert_eq!(tr!("Hello {name}", name = "world"), "Hello world");
        assert_eq!(trn!("{n} file", "{n} files", 1usize), "1 file");
        assert_eq!(
            trn!("{n} file in {place}", "{n} files in {place}", 4usize, place = "here"),
            "4 files in here"
        );
        assert_eq!(tr_noop!("button" => "Open"), "Open");
    }
}
