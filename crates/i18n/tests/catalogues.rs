//! The catalogues in `translations/` are what the program reads: every language has its file, with the
//! header Slint and the program both rely on.

use std::fs;
use std::path::PathBuf;

use openstentor_i18n::{Catalogue, LANGUAGES, PSEUDO};

const PLURAL_FORMS: [(&str, &str); 9] = [
    ("fr", "nplurals=2; plural=(n > 1);"),
    ("de", "nplurals=2; plural=(n != 1);"),
    ("nl", "nplurals=2; plural=(n != 1);"),
    ("it", "nplurals=2; plural=(n != 1);"),
    ("es", "nplurals=2; plural=(n != 1);"),
    ("zh", "nplurals=1; plural=0;"),
    (
        "ru",
        "nplurals=3; plural=(n%10==1 && n%100!=11 ? 0 : n%10>=2 && n%10<=4 && (n%100<10 || n%100>=20) ? 1 : 2);",
    ),
    ("da", "nplurals=2; plural=(n != 1);"),
    (PSEUDO, "nplurals=2; plural=(n != 1);"),
];

fn catalogue_of(code: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../translations")
        .join(code)
        .join("LC_MESSAGES")
        .join("openstentor-ui.po");
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

#[test]
fn every_language_has_its_catalogue_with_the_right_plural_forms() {
    for (code, forms) in PLURAL_FORMS {
        let text = catalogue_of(code);
        assert!(text.contains(&format!("\"Language: {code}\\n\"")), "{code}: language header");
        assert!(text.contains(&format!("\"Plural-Forms: {forms}\\n\"")), "{code}: plural forms");
    }
}

#[test]
fn the_languages_of_the_settings_are_those_of_the_catalogues() {
    let codes: Vec<&str> = LANGUAGES.iter().map(|l| l.code).filter(|c| *c != "en").collect();
    let in_table: Vec<&str> = PLURAL_FORMS.iter().map(|(c, _)| *c).filter(|c| *c != PSEUDO).collect();
    assert_eq!(codes, in_table);
}

#[test]
fn the_pseudo_language_translates_every_text_with_longer_words() {
    let pseudo = Catalogue::parse(&catalogue_of(PSEUDO));
    assert!(pseudo.len() > 1000);
    let english = "Follow the computer";
    let shown = pseudo.get("", english).and_then(|forms| forms.first()).cloned().unwrap_or_default();
    assert!(shown.starts_with('[') && shown.ends_with(']'), "{shown}");
    assert!(shown.chars().count() > english.chars().count());
}
