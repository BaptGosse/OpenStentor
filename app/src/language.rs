//! The language of the interface: the one the computer asks for, or the one the user chose.
//!
//! The texts of the interface are bundled by Slint and switch at once; the ones Rust makes come
//! from the same catalogues through [`openstentor_i18n`]. A text that is not translated is shown in
//! English.

use std::sync::OnceLock;

use openstentor_i18n::{self as i18n, ENGLISH, LANGUAGES, PSEUDO, tr};
use slint::ComponentHandle;

use crate::window::Component;
use crate::{Theme, platform};

/// What the preferences keep to follow the computer.
pub const FOLLOW: &str = "";

/// The names the Settings offer, the first one following the computer.
pub fn choices() -> Vec<String> {
    std::iter::once(tr!("Follow the computer")).chain(LANGUAGES.iter().map(|l| l.name.to_string())).collect()
}

/// The place in [`choices`] of what the preferences keep; the first for a word that is no language.
pub fn index(saved: &str) -> i32 {
    LANGUAGES.iter().position(|l| l.code == saved).map_or(0, |i| i as i32 + 1)
}

/// What the preferences keep for the place `index` of [`choices`].
pub fn saved(index: i32) -> &'static str {
    usize::try_from(index)
        .ok()
        .and_then(|i| i.checked_sub(1))
        .and_then(|i| LANGUAGES.get(i))
        .map_or(FOLLOW, |l| l.code)
}

/// What `--language` accepts: the code of a language, or `qps` for longer words and accents.
pub fn parse(word: &str) -> Result<String, String> {
    let code = i18n::from_tag(word).filter(|code| word.eq_ignore_ascii_case(code));
    code.map(str::to_string).ok_or_else(|| {
        let known: Vec<&str> = LANGUAGES.iter().map(|l| l.code).collect();
        format!("`{word}` is not a language of OpenStentor: use {} or {PSEUDO}", known.join(", "))
    })
}

/// Puts the program in the language `saved` (empty to follow the computer) and gives the code of the
/// language in force. Slint switches the texts of the interface, at once.
pub fn choose(saved: &str) -> &'static str {
    let code = i18n::set(saved);
    let _ = slint::select_bundled_translation(code);
    code
}

/// The family that draws the letters of `code` where Radio Canada has none: Simplified Chinese
/// needs the Han characters of the Simplified variant, which the computer would not pick itself
/// when it is not set to Chinese. Cyrillic is drawn by the fallback fonts of the system.
fn family(code: &str) -> String {
    static CHINESE: OnceLock<String> = OnceLock::new();
    match code {
        "zh" => CHINESE.get_or_init(|| platform::chinese_font().unwrap_or_default()).clone(),
        _ => String::new(),
    }
}

/// Gives a window the family of the language in force.
pub fn dress(window: &Component) {
    window.global::<Theme>().set_font_override(family(i18n::current()).into());
}

/// What to start with. The demo and the pictures do not depend on the computer that runs them:
/// they are in English unless `asked` says otherwise.
pub fn at_start<'a>(asked: Option<&'a str>, pictured: bool, saved: &'a str) -> &'a str {
    asked.unwrap_or(if pictured { ENGLISH } else { saved })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_settings_list_the_computer_then_each_language() {
        assert_eq!(index(""), 0);
        assert_eq!(index("en"), 1);
        assert_eq!(index("da"), LANGUAGES.len() as i32);
        assert_eq!(index("qps"), 0);
        assert_eq!(index("klingon"), 0);
        for (i, language) in LANGUAGES.iter().enumerate() {
            assert_eq!(saved(i as i32 + 1), language.code);
            assert_eq!(index(language.code), i as i32 + 1);
        }
        assert_eq!(saved(0), FOLLOW);
        assert_eq!(saved(-1), FOLLOW);
        assert_eq!(saved(99), FOLLOW);
        assert_eq!(choices().len(), LANGUAGES.len() + 1);
    }

    #[test]
    fn the_pictures_are_in_english_unless_asked_otherwise() {
        assert_eq!(at_start(None, true, "fr"), "en");
        assert_eq!(at_start(Some("de"), true, "fr"), "de");
        assert_eq!(at_start(None, false, "fr"), "fr");
        assert_eq!(at_start(None, false, ""), "");
        assert_eq!(at_start(Some("ru"), false, "fr"), "ru");
    }

    #[test]
    fn the_command_line_names_a_language_by_its_code() {
        assert_eq!(parse("fr").as_deref(), Ok("fr"));
        assert_eq!(parse("ZH").as_deref(), Ok("zh"));
        assert_eq!(parse("qps").as_deref(), Ok("qps"));
        assert!(parse("fr-FR").is_err());
        assert!(parse("pt").is_err());
        assert!(parse("").is_err());
    }
}
