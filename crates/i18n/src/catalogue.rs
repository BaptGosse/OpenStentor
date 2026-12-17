//! Reads the gettext catalogues (`.po`) that translators fill.

use std::collections::HashMap;

/// The translated texts of one language: by context (empty without one), then by English text, the
/// forms of the translation (one, or one per plural form).
#[derive(Debug, Default)]
pub struct Catalogue {
    messages: HashMap<String, HashMap<String, Vec<String>>>,
}

#[derive(Clone, Copy)]
enum Field {
    Context,
    Id,
    Plural,
    Form(usize),
}

#[derive(Default)]
struct Entry {
    context: String,
    id: String,
    forms: Vec<String>,
    fuzzy: bool,
    obsolete: bool,
    started: bool,
}

impl Catalogue {
    /// Reads a catalogue. Texts that are empty, marked `fuzzy` or obsolete count as not translated,
    /// as they do for Slint.
    pub fn parse(text: &str) -> Catalogue {
        let mut catalogue = Catalogue::default();
        let mut entry = Entry::default();
        let mut field = None;
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() {
                catalogue.keep(std::mem::take(&mut entry));
                field = None;
            } else if line.starts_with("#~") {
                entry.obsolete = true;
            } else if let Some(flags) = line.strip_prefix("#,") {
                if !entry.forms.is_empty() {
                    catalogue.keep(std::mem::take(&mut entry));
                }
                entry.fuzzy |= flags.split(',').any(|f| f.trim() == "fuzzy");
            } else if line.starts_with('#') {
                if !entry.forms.is_empty() {
                    catalogue.keep(std::mem::take(&mut entry));
                }
            } else if line.starts_with('"') {
                if let (Some(field), Some(piece)) = (field, quoted(line)) {
                    entry.append(field, &piece);
                }
            } else if let Some((keyword, rest)) = line.split_once(char::is_whitespace) {
                let Some(piece) = quoted(rest.trim()) else { continue };
                let next = match keyword {
                    "msgctxt" => Some(Field::Context),
                    "msgid" => Some(Field::Id),
                    "msgid_plural" => Some(Field::Plural),
                    "msgstr" => Some(Field::Form(0)),
                    other => other
                        .strip_prefix("msgstr[")
                        .and_then(|n| n.strip_suffix(']'))
                        .and_then(|n| n.parse().ok())
                        .map(Field::Form),
                };
                let Some(next) = next else { continue };
                if matches!(next, Field::Context | Field::Id) && !entry.forms.is_empty() {
                    catalogue.keep(std::mem::take(&mut entry));
                }
                entry.started = true;
                field = Some(next);
                entry.append(next, &piece);
            }
        }
        catalogue.keep(entry);
        catalogue
    }

    fn keep(&mut self, entry: Entry) {
        let complete = !entry.forms.is_empty() && entry.forms.iter().all(|form| !form.is_empty());
        if !entry.started || entry.id.is_empty() || entry.fuzzy || entry.obsolete || !complete {
            return;
        }
        self.messages.entry(entry.context).or_default().insert(entry.id, entry.forms);
    }

    /// The forms of the translation of `id`, if there is one.
    pub fn get(&self, context: &str, id: &str) -> Option<&[String]> {
        self.messages.get(context)?.get(id).map(Vec::as_slice)
    }

    /// How many texts are translated.
    pub fn len(&self) -> usize {
        self.messages.values().map(HashMap::len).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.messages.is_empty()
    }
}

impl Entry {
    fn append(&mut self, field: Field, piece: &str) {
        match field {
            Field::Context => self.context.push_str(piece),
            Field::Id => self.id.push_str(piece),
            Field::Plural => {}
            Field::Form(n) => {
                if self.forms.len() <= n {
                    self.forms.resize(n + 1, String::new());
                }
                self.forms[n].push_str(piece);
            }
        }
    }
}

/// What a line holds between its first and its last double quote, with the escapes read.
fn quoted(line: &str) -> Option<String> {
    let inside = line.strip_prefix('"')?.strip_suffix('"')?;
    let mut out = String::with_capacity(inside.len());
    let mut chars = inside.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('r') => out.push('\r'),
            Some(other) => out.push(other),
            None => {}
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = r#"
# A comment
msgid ""
msgstr ""
"Language: fr\n"
"Plural-Forms: nplurals=2; plural=(n > 1);\n"

#: app/src/main.rs
#, rust-format
msgid "Copied"
msgstr "Copié"

msgctxt "button"
msgid "Open"
msgstr "Ouvrir"

#, fuzzy
msgid "Draft"
msgstr "Brouillon"

msgid "Empty"
msgstr ""

#, rust-format
msgid "{n} file"
msgid_plural "{n} files"
msgstr[0] "{n} fichier"
msgstr[1] "{n} fichiers"

msgid "Long"
msgstr ""
"Une ligne "
"coupée \"ici\"\n"
"#;

    #[test]
    fn a_catalogue_keeps_what_is_translated() {
        let catalogue = Catalogue::parse(TEXT);
        assert_eq!(catalogue.get("", "Copied"), Some(&["Copié".to_string()][..]));
        assert_eq!(catalogue.get("button", "Open"), Some(&["Ouvrir".to_string()][..]));
        assert_eq!(catalogue.get("", "Open"), None);
        assert_eq!(catalogue.get("", "Draft"), None);
        assert_eq!(catalogue.get("", "Empty"), None);
        assert_eq!(catalogue.get("", "{n} file").map(<[String]>::len), Some(2));
        assert_eq!(catalogue.get("", "Long"), Some(&["Une ligne coupée \"ici\"\n".to_string()][..]));
        assert_eq!(catalogue.len(), 4);
    }

    #[test]
    fn an_empty_catalogue_translates_nothing() {
        assert!(Catalogue::parse("").is_empty());
    }
}
