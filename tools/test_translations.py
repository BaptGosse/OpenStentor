"""Tests of tools/translations.py: python3 -m unittest discover -s tools -p 'test_*.py'"""

import importlib.util
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location("translations", Path(__file__).with_name("translations.py"))
translations = importlib.util.module_from_spec(spec)
spec.loader.exec_module(translations)


class Text:
    def __init__(self, context, msgid, plural=""):
        self.context, self.msgid, self.plural = context, msgid, plural
        self.files, self.flags = ["a.slint"], []

    @property
    def key(self):
        return (self.context, self.msgid)


class Reading(unittest.TestCase):
    def test_a_slint_text_with_a_context_and_a_plural_is_read(self):
        found = []
        text = 'a: @tr("ctx" => "{n} file" | "{n} files" % c, c); // @tr("no")\nb: @tr("Plain \\"quoted\\"");'
        translations.slint_texts(translations.ROOT / "x.slint", text, lambda t, p, r: found.append(t), [])
        self.assertEqual([(t.context, t.msgid, t.plural) for t in found],
                         [("ctx", "{n} file", "{n} files"), ("", 'Plain "quoted"', "")])

    def test_a_rust_text_must_name_the_arguments_its_placeholders_use(self):
        found, problems = [], []
        text = 'let a = tr!("Hello {name}", name = n); let b = tr!("Hi {who}"); let c = trn!("{n} a", "{n} b", k);'
        translations.rust_texts(translations.ROOT / "x.rs", text, lambda t, p, r: found.append(t), problems)
        self.assertEqual(len(found), 3)
        self.assertEqual(len(problems), 1)
        self.assertIn("who", problems[0])

    def test_a_line_continuation_joins_the_text(self):
        found = []
        text = 'tr!("one \\\n         two")'
        translations.rust_texts(translations.ROOT / "x.rs", text, lambda t, p, r: found.append(t), [])
        self.assertEqual(found[0].msgid, "one two")


class Catalogues(unittest.TestCase):
    def test_a_translation_survives_an_update_and_a_small_change_comes_back_fuzzy(self):
        old = translations.Entry()
        old.msgid, old.forms = "Hide this message", ["Masquer ce message"]
        renamed = translations.Entry()
        renamed.msgid, renamed.forms = "Hide this old message", ["Cache l'ancien message"]
        template = [Text("", "Hide this message"), Text("", "Hide this old messages")]
        merged, obsolete = translations.merge("fr", template, {old.key: old, renamed.key: renamed})
        self.assertEqual(merged[0].forms, ["Masquer ce message"])
        self.assertEqual(merged[0].flags, [])
        self.assertEqual(merged[1].forms, ["Cache l'ancien message"])
        self.assertIn("fuzzy", merged[1].flags)
        self.assertEqual([e.msgid for e in obsolete], ["Hide this old message"])

    def test_a_catalogue_written_is_read_back(self):
        entry = translations.Entry()
        entry.msgid, entry.plural, entry.forms = "{n} file", "{n} files", ["{n} fichier", "{n} fichiers"]
        entry.files = ["a.rs"]
        text = translations.render("fr", [entry], [])
        path = Path(__file__).with_name("_roundtrip.po")
        try:
            path.write_text(text, encoding="utf-8")
            read = translations.read_catalogue(path)
        finally:
            path.unlink()
        self.assertEqual(read[("", "{n} file")].forms, ["{n} fichier", "{n} fichiers"])


class Checking(unittest.TestCase):
    def test_placeholders_are_compared_by_name_and_count(self):
        self.assertEqual(translations.placeholders("{a} and {b} {{braces}}"), translations.placeholders("{b} {a}"))
        self.assertNotEqual(translations.placeholders("{a}"), translations.placeholders("{a} {a}"))

    def test_the_pseudo_language_keeps_the_placeholders_and_makes_longer_text(self):
        text = "Copied {n} recordings to {place}"
        shown = translations.pseudo(text)
        self.assertTrue(shown.startswith("[") and shown.endswith("]"))
        self.assertEqual(translations.placeholders(shown), translations.placeholders(text))
        self.assertGreater(len(shown), len(text) * 1.3)


class PlainLiterals(unittest.TestCase):
    def test_a_word_given_to_a_label_function_without_tr_is_reported(self):
        text = 'rows.push(heading("Reverb"));\nrows.push(choice("midi.send", &tr!("Sends"), vec!["Both", tr!("Note")], 0).tip("Hold on."));'
        found = [(name, literal) for _, name, literal in translations.plain_literals(None, text)]
        self.assertEqual(found, [("heading", "Reverb"), ("choice", "Both"), ("tip", "Hold on.")])

    def test_translated_texts_keys_and_units_are_left_alone(self):
        text = 'let a = choice("mixer.action", &tr!("Action"), actions, 0);\nswitch(key, &tr_noop!("On"), true).tip(&tr!("Off: {x}", x = "Y"));\nlabel("USB");'
        self.assertEqual(translations.plain_literals(None, text), [])


if __name__ == "__main__":
    unittest.main()
