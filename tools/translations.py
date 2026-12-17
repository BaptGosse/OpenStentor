#!/usr/bin/env python3
"""Keeps the translation catalogues of OpenStentor in step with the sources.

    tools/translations.py update   find every text, rewrite the template and bring each language up to date
    tools/translations.py check    say what is missing, wrong or out of date, and which texts of the pages skipped tr!; exit 1 on a mistake
    tools/translations.py stats    count the texts and the words

A text is an `@tr(...)` of a `.slint` file, or a `tr!`, `trn!` or `tr_noop!` of a `.rs` file. Everything
goes into one template, `translations/openstentor-ui.pot`, and one catalogue per language,
`translations/<code>/LC_MESSAGES/openstentor-ui.po`. Updating keeps every translation made: a text whose
English changed a little comes back marked `fuzzy` (shown in English until a person reviews it), and
a text that disappeared stays at the end of the file as an obsolete entry. The pseudo-language `qps`
is made from the template and is rewritten at each update; it is not offered in the settings.

Only the standard library is needed.
"""

import argparse
import difflib
import re
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DOMAIN = "openstentor-ui"
TRANSLATIONS = ROOT / "translations"
TEMPLATE = TRANSLATIONS / f"{DOMAIN}.pot"
SLINT_DIR = ROOT / "crates" / "ui" / "ui"
RUST_DIRS = [ROOT / "app" / "src", ROOT / "crates"]
BUGS = "https://github.com/BaptGosse/OpenStentor/issues"

RU_PLURAL = "(n%10==1 && n%100!=11 ? 0 : n%10>=2 && n%10<=4 && (n%100<10 || n%100>=20) ? 1 : 2)"

# code: (name in English, number of plural forms, plural rule)
LANGUAGES = {
    "fr": ("French", 2, "(n > 1)"),
    "de": ("German", 2, "(n != 1)"),
    "nl": ("Dutch", 2, "(n != 1)"),
    "it": ("Italian", 2, "(n != 1)"),
    "es": ("Spanish", 2, "(n != 1)"),
    "zh": ("Chinese (Simplified)", 1, "0"),
    "ru": ("Russian", 3, RU_PLURAL),
    "da": ("Danish", 2, "(n != 1)"),
}
PSEUDO = "qps"
PSEUDO_LANGUAGE = ("Pseudo-language for checks", 2, "(n != 1)")
ALL = {**LANGUAGES, PSEUDO: PSEUDO_LANGUAGE}


class Mistake(Exception):
    pass


# ---------------------------------------------------------------- reading the sources


class Text:
    """One text to translate, with where it is used."""

    def __init__(self, context, msgid, plural):
        self.context = context
        self.msgid = msgid
        self.plural = plural
        self.files = []
        self.rust = False

    @property
    def key(self):
        return (self.context, self.msgid)

    def add(self, file, rust):
        if file not in self.files:
            self.files.append(file)
        self.rust = self.rust or rust


def line_of(text, offset):
    return text.count("\n", 0, offset) + 1


def read_string(text, i, rust):
    """The string literal that starts at `text[i]` (a double quote): its value and the offset after it."""
    assert text[i] == '"'
    out = []
    i += 1
    while i < len(text):
        c = text[i]
        if c == '"':
            return "".join(out), i + 1
        if c != "\\":
            out.append(c)
            i += 1
            continue
        e = text[i + 1] if i + 1 < len(text) else ""
        i += 2
        simple = {"n": "\n", "t": "\t", "r": "\r", '"': '"', "\\": "\\", "'": "'", "0": "\0"}
        if e in simple:
            out.append(simple[e])
        elif e == "u" and text[i : i + 1] == "{":
            end = text.index("}", i)
            out.append(chr(int(text[i + 1 : end], 16)))
            i = end + 1
        elif e == "\n" and rust:
            while i < len(text) and text[i] in " \t\r\n":
                i += 1
        else:
            out.append("\\" + e)
    raise Mistake("a string does not end")


RAW = re.compile(r'b?r(#*)"')


def skip_space(text, i):
    while i < len(text) and text[i].isspace():
        i += 1
    return i


def top_level_arguments(text, i):
    """Names given to the arguments (`name = value`) of a call whose parenthesis closes after `i`."""
    names, depth, start = [], 0, i
    while i < len(text):
        c = text[i]
        if c == '"':
            _, i = read_string(text, i, True)
            continue
        if c in "([{":
            depth += 1
        elif c in ")]}":
            if depth == 0:
                break
            depth -= 1
        elif c == "," and depth == 0:
            names.append(text[start:i])
            start = i + 1
        i += 1
    names.append(text[start:i])
    found = []
    for part in names:
        m = re.match(r"\s*([A-Za-z_][A-Za-z0-9_]*)\s*=(?!=)", part)
        if m:
            found.append(m.group(1))
    return found


def scan(text, markers, rust):
    """Offsets just after each marker (`@tr(`, `tr!(`…) found in code, not in a comment nor a string."""
    i, found = 0, []
    while i < len(text):
        c = text[i]
        if text.startswith("//", i):
            i = text.find("\n", i)
            i = len(text) if i < 0 else i
        elif text.startswith("/*", i):
            i = text.find("*/", i)
            i = len(text) if i < 0 else i + 2
        elif c == '"':
            _, i = read_string(text, i, rust)
        elif rust and c in "rb" and (i == 0 or not (text[i - 1].isalnum() or text[i - 1] == "_")) and RAW.match(text, i):
            hashes = RAW.match(text, i).group(1)
            end = text.find('"' + hashes, RAW.match(text, i).end())
            i = len(text) if end < 0 else end + 1 + len(hashes)
        elif c == "'" and rust:
            m = re.match(r"'(?:\\.[^']*|[^\\'])'", text[i:])
            i += len(m.group(0)) if m else 1
        else:
            for marker in markers:
                if text.startswith(marker, i) and (not rust or i == 0 or not (text[i - 1].isalnum() or text[i - 1] == "_")):
                    found.append((marker, i + len(marker)))
                    i += len(marker) - 1
                    break
            i += 1
    return found


def slint_texts(path, text, add, problems):
    for _, i in scan(text, ["@tr("], False):
        where = f"{path.relative_to(ROOT)}:{line_of(text, i)}"
        i = skip_space(text, i)
        if i >= len(text) or text[i] != '"':
            problems.append(f"{where}: @tr must start with a text between double quotes")
            continue
        first, i = read_string(text, i, False)
        i = skip_space(text, i)
        context = ""
        if text.startswith("=>", i):
            context = first
            i = skip_space(text, i + 2)
            first, i = read_string(text, i, False)
            i = skip_space(text, i)
        plural = ""
        if text.startswith("|", i):
            i = skip_space(text, i + 1)
            plural, i = read_string(text, i, False)
        add(Text(context, first, plural), path, False)


def rust_texts(path, text, add, problems):
    found = re.search(r"#\[cfg\(test\)\]\s*(?:pub(?:\([a-z]+\))?\s+)?mod\s", text)
    if found:
        text = text[: found.start()]
    for marker, i in scan(text, ["trn!(", "tr_noop!(", "tr!("], True):
        where = f"{path.relative_to(ROOT)}:{line_of(text, i)}"
        i = skip_space(text, i)
        if text[i : i + 1] == "$":
            continue
        if text[i : i + 1] != '"':
            problems.append(f"{where}: {marker[:-2]} must start with a text between double quotes")
            continue
        first, i = read_string(text, i, True)
        i = skip_space(text, i)
        context, plural = "", ""
        if marker != "trn!(" and text.startswith("=>", i):
            context = first
            i = skip_space(text, i + 2)
            if text[i : i + 1] == "$":
                continue
            if text[i : i + 1] != '"':
                problems.append(f"{where}: the text after a context must be between double quotes")
                continue
            first, i = read_string(text, i, True)
            i = skip_space(text, i)
        if marker == "trn!(":
            if text[i : i + 1] != ",":
                problems.append(f"{where}: trn! takes the singular, the plural and a number")
                continue
            i = skip_space(text, i + 1)
            if text[i : i + 1] != '"':
                problems.append(f"{where}: the plural of trn! must be between double quotes")
                continue
            plural, i = read_string(text, i, True)
        names = top_level_arguments(text, i)
        used = set(re.findall(r"(?<!\{)\{([A-Za-z_][A-Za-z0-9_]*)\}(?!\})", first + plural))
        if marker == "trn!(":
            used.discard("n")
        if len(names) != len(set(names)):
            problems.append(f"{where}: an argument is named twice in \"{first}\"")
        if used != set(names):
            problems.append(
                f"{where}: arguments {sorted(names)} do not match the placeholders {sorted(used)} of \"{first}\""
            )
        add(Text(context, first, plural), path, True)


def rust_files(root):
    for path in sorted(root.rglob("*.rs")):
        parts = path.relative_to(ROOT).parts
        if "tests" in parts or "target" in parts or "windows" in parts[:2] or path.name == "tests.rs":
            continue
        yield path


def collect():
    """Every text of the sources: a dictionary by key, in the order of the files, and the problems met."""
    texts, problems = {}, []

    def add(new, path, rust):
        known = texts.setdefault(new.key, new)
        if known.plural != new.plural:
            problems.append(
                f"{path.relative_to(ROOT)}: \"{new.msgid}\" has two plural forms: "
                f"\"{known.plural}\" and \"{new.plural}\""
            )
        known.add(str(path.relative_to(ROOT)), rust)

    for path in sorted(SLINT_DIR.rglob("*.slint")):
        slint_texts(path, path.read_text(encoding="utf-8"), add, problems)
    for root in RUST_DIRS:
        for path in rust_files(root):
            rust_texts(path, path.read_text(encoding="utf-8"), add, problems)
    return texts, problems


# ---------------------------------------------------------------- reading and writing catalogues


def escape(text):
    return text.replace("\\", "\\\\").replace('"', '\\"').replace("\t", "\\t").replace("\r", "\\r").replace("\n", "\\n")


def quoted(keyword, text):
    pieces = [piece for piece in re.split(r"(?<=\\n)", escape(text)) if piece]
    if len(pieces) <= 1:
        return f'{keyword} "{escape(text)}"\n'
    return f'{keyword} ""\n' + "".join(f'"{piece}"\n' for piece in pieces)


def unquote(line):
    inside = line.strip()[1:-1]
    out, i = [], 0
    while i < len(inside):
        c = inside[i]
        if c == "\\" and i + 1 < len(inside):
            i += 1
            out.append({"n": "\n", "t": "\t", "r": "\r"}.get(inside[i], inside[i]))
        else:
            out.append(c)
        i += 1
    return "".join(out)


class Entry:
    def __init__(self):
        self.context = ""
        self.msgid = ""
        self.plural = ""
        self.forms = []
        self.flags = []
        self.files = []
        self.obsolete = False

    @property
    def key(self):
        return (self.context, self.msgid)

    @property
    def fuzzy(self):
        return "fuzzy" in self.flags

    @property
    def translated(self):
        return bool(self.forms) and all(self.forms) and not self.fuzzy


def read_catalogue(path):
    """The entries of a catalogue, the header excluded, by key."""
    entries = {}
    if not path.exists():
        return entries
    for block in re.split(r"\n\s*\n", path.read_text(encoding="utf-8")):
        entry, field = Entry(), None
        for raw in block.split("\n"):
            line = raw.strip()
            if line.startswith("#~"):
                entry.obsolete = True
                line = line[2:].strip()
            if not line:
                continue
            if line.startswith("#:"):
                entry.files.extend(line[2:].split())
            elif line.startswith("#,"):
                entry.flags.extend(f.strip() for f in line[2:].split(","))
            elif line.startswith("#"):
                continue
            elif line.startswith('"'):
                if field == "context":
                    entry.context += unquote(line)
                elif field == "id":
                    entry.msgid += unquote(line)
                elif field == "plural":
                    entry.plural += unquote(line)
                elif isinstance(field, int):
                    entry.forms[field] += unquote(line)
            else:
                keyword, _, rest = line.partition(" ")
                if keyword == "msgctxt":
                    field, entry.context = "context", unquote(rest)
                elif keyword == "msgid":
                    field, entry.msgid = "id", unquote(rest)
                elif keyword == "msgid_plural":
                    field, entry.plural = "plural", unquote(rest)
                elif keyword == "msgstr":
                    field = 0
                    entry.forms = [unquote(rest)]
                elif keyword.startswith("msgstr["):
                    field = int(keyword[7:-1])
                    while len(entry.forms) <= field:
                        entry.forms.append("")
                    entry.forms[field] = unquote(rest)
        if entry.msgid:
            entries[entry.key] = entry
    return entries


def header(code):
    name, forms, rule = ALL.get(code, ("", 2, "(n != 1)"))
    lines = [
        f"# OpenStentor, {name or 'template'}." if code else "# OpenStentor, template.",
        "#",
        "# Translate the text after msgstr. Keep every {placeholder} as it is. The notes for translators are in",
        "# docs/translating-app.md.",
        'msgid ""',
        'msgstr ""',
        '"Project-Id-Version: OpenStentor\\n"',
        f'"Report-Msgid-Bugs-To: {BUGS}\\n"',
    ]
    if code:
        lines.append(f'"Language: {code}\\n"')
    lines += [
        '"MIME-Version: 1.0\\n"',
        '"Content-Type: text/plain; charset=UTF-8\\n"',
        '"Content-Transfer-Encoding: 8bit\\n"',
        f'"Plural-Forms: nplurals={forms}; plural={rule};\\n"',
    ]
    return "\n".join(lines) + "\n"


def write_entry(out, entry, forms_count, obsolete=False):
    prefix = "#~ " if obsolete else ""

    def put(text):
        out.append("".join(prefix + line + "\n" for line in text.splitlines()))

    if not obsolete:
        for file in entry.files[:3]:
            out.append(f"#: {file}\n")
    if entry.flags:
        out.append("#, " + ", ".join(sorted(set(entry.flags), key=lambda f: (f != "fuzzy", f))) + "\n")
    if entry.context:
        put(quoted("msgctxt", entry.context))
    put(quoted("msgid", entry.msgid))
    if entry.plural:
        put(quoted("msgid_plural", entry.plural))
        for n in range(forms_count):
            form = entry.forms[n] if n < len(entry.forms) else ""
            put(quoted(f"msgstr[{n}]", form))
    else:
        put(quoted("msgstr", entry.forms[0] if entry.forms else ""))
    out.append("\n")


def render(code, entries, obsolete):
    """The text of a catalogue: header, current entries, then the obsolete ones that hold a translation."""
    forms = ALL[code][1] if code in ALL else 2
    out = [header(code), "\n"]
    for entry in entries:
        write_entry(out, entry, forms)
    for entry in obsolete:
        write_entry(out, entry, forms, obsolete=True)
    return "".join(out).rstrip("\n") + "\n"


# ---------------------------------------------------------------- updating


def template_entries(texts):
    entries = []
    for text in texts.values():
        entry = Entry()
        entry.context, entry.msgid, entry.plural = text.context, text.msgid, text.plural
        entry.files = text.files
        entry.flags = ["rust-format"] if text.rust else []
        entries.append(entry)
    return entries


def merge(code, template, old):
    """The entries of a language: the template with the translations kept, and the obsolete ones."""
    forms = ALL[code][1]
    keys = {t.key for t in template}
    stale = {k: e for k, e in old.items() if k not in keys and any(e.forms)}
    merged = []
    for text in template:
        entry = Entry()
        entry.context, entry.msgid, entry.plural = text.context, text.msgid, text.plural
        entry.files, entry.flags = text.files, [f for f in text.flags]
        before = old.get(text.key)
        if before is not None and before.plural == text.plural and any(before.forms):
            entry.forms = (before.forms + [""] * forms)[: forms if text.plural else 1]
            if before.fuzzy:
                entry.flags.append("fuzzy")
        elif before is not None and any(before.forms):
            entry.forms = (before.forms + [""] * forms)[: forms if text.plural else 1]
            entry.flags.append("fuzzy")
        else:
            near = [
                (difflib.SequenceMatcher(None, text.msgid, s.msgid).ratio(), s)
                for s in stale.values()
                if s.context == text.context and bool(s.plural) == bool(text.plural)
            ]
            ratio, best = max(near, key=lambda pair: pair[0], default=(0.0, None))
            if best is not None and ratio >= 0.8:
                entry.forms = (best.forms + [""] * forms)[: forms if text.plural else 1]
                entry.flags.append("fuzzy")
            else:
                entry.forms = [""] * (forms if text.plural else 1)
        merged.append(entry)
    obsolete = [e for k, e in old.items() if k not in keys and any(e.forms)]
    return merged, obsolete


def pseudo(text):
    """English with accents and longer words, in square brackets, so that a cut shows."""
    table = str.maketrans("aeioucnszyAEIOUCNSZY", "áéíöüçñšžýÁÉÍÖÜÇÑŠŽÝ")
    parts = re.split(r"(\{\{|\}\}|\{[^{}]*\})", text)
    body = "".join(p if p.startswith("{") else p.translate(table) for p in parts)
    letters = sum(c.isalpha() for c in text)
    extra = max(2, round(letters * (0.8 if letters <= 10 else 0.4)))
    pool = ("ñöñöéñöÿ" * (extra // 8 + 1))[:extra]
    filler = " ".join(pool[i : i + 5] for i in range(0, extra, 5))
    return "[" + body + " " + filler + "]"


def pseudo_catalogue(template):
    entries = []
    for text in template:
        entry = Entry()
        entry.context, entry.msgid, entry.plural = text.context, text.msgid, text.plural
        entry.files, entry.flags = text.files, list(text.flags)
        entry.forms = [pseudo(text.msgid), pseudo(text.plural)] if text.plural else [pseudo(text.msgid)]
        entries.append(entry)
    return entries


def catalogue_path(code):
    return TRANSLATIONS / code / "LC_MESSAGES" / f"{DOMAIN}.po"


def write_if_changed(path, text):
    if path.exists() and path.read_text(encoding="utf-8") == text:
        return False
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")
    return True


def update():
    texts, problems = collect()
    if problems:
        raise Mistake("\n".join(problems))
    template = template_entries(texts)
    changed = write_if_changed(TEMPLATE, render("", template, []))
    print(f"template: {len(template)} texts{' (written)' if changed else ''}")
    for code in LANGUAGES:
        path = catalogue_path(code)
        merged, obsolete = merge(code, template, read_catalogue(path))
        changed = write_if_changed(path, render(code, merged, obsolete))
        done = sum(1 for e in merged if e.translated)
        print(f"{code}: {done}/{len(merged)} translated{', ' + str(len(obsolete)) + ' obsolete' if obsolete else ''}{' (written)' if changed else ''}")
    changed = write_if_changed(catalogue_path(PSEUDO), render(PSEUDO, pseudo_catalogue(template), []))
    print(f"{PSEUDO}: made from the template{' (written)' if changed else ''}")


# ---------------------------------------------------------------- texts that skipped tr!

TEXT_FUNCTIONS = ["label", "hint", "tip", "heading", "note", "choice", "Row::new"]
# The functions of the comparison and of the restore that make a sentence, a name or a reason.
RESTORE_FUNCTIONS = ["skip", "unclassified", "structural", "titled", "sentence", "change", "write_str"]
RESTORE_FILES = ["app/src/chord.rs", "app/src/pages/shows.rs", "crates/device/src/restore.rs"]
RESTORE_DIRS = ["crates/device/src/restore"]
# Literals that are given to those functions and are not words a person reads: a brand, a unit, a key.
NOT_TRANSLATED = {"USB", "MIDI", "OSC", "dB", "Hz", "kHz"}
TRANSLATED_CALLS = ["trn!(", "tr_noop!(", "tr!("]


def closing(text, i):
    """The offset of the parenthesis that closes the one opened just before `text[i]`."""
    depth = 0
    while i < len(text):
        c = text[i]
        if c == '"':
            _, i = read_string(text, i, True)
            continue
        if c in "([{":
            depth += 1
        elif c in ")]}":
            if depth == 0:
                return i
            depth -= 1
        i += 1
    return len(text)


def plain_literals(path, text, functions=TEXT_FUNCTIONS, any_case=False):
    """Words given in plain English to the functions that make a label, a hint, a tip, a heading, a
    note or a choice, with the line where they are. A sentence of the restore may start in lower case."""
    found = []
    marks = scan(text, [name + "(" for name in functions], True)
    for marker, start in marks:
        end = closing(text, start)
        span = text[start:end]
        for _, inner in scan(span, TRANSLATED_CALLS, True):
            inner_end = closing(span, inner)
            span = span[:inner] + " " * (inner_end - inner) + span[inner_end:]
        i = 0
        while i < len(span):
            if span[i] == '"':
                literal, after = read_string(span, i, True)
                words = re.findall(r"[A-Za-z]{2,}", literal)
                if words and (any_case or literal[:1].isupper()) and literal not in NOT_TRANSLATED:
                    found.append((line_of(text, start + i), marker[:-1], literal))
                i = after
            else:
                i += 1
    return found


def literals_without_tr():
    problems = []
    checked = [(path, TEXT_FUNCTIONS, False) for path in sorted((ROOT / "app" / "src" / "pages").rglob("*.rs"))]
    restore = [ROOT / name for name in RESTORE_FILES]
    for name in RESTORE_DIRS:
        restore += sorted((ROOT / name).rglob("*.rs"))
    checked += [(path, RESTORE_FUNCTIONS, True) for path in restore if path.name != "tests.rs"]
    for path, functions, any_case in checked:
        text = path.read_text(encoding="utf-8")
        cut = re.search(r"#\[cfg\(test\)\]\s*(?:pub(?:\([a-z]+\))?\s+)?mod\s", text)
        if cut:
            text = text[: cut.start()]
        for line, name, literal in plain_literals(path, text, functions, any_case):
            problems.append(
                f"{path.relative_to(ROOT)}:{line}: \"{literal}\" goes to {name}() without tr!"
            )
    return problems


# ---------------------------------------------------------------- checking


def placeholders(text):
    """The `{…}` of a text, with `{{` and `}}` set aside: Slint's `{}` and `{0}`, Rust's `{name}`."""
    return Counter(re.findall(r"(?<!\{)\{([^{}]*)\}(?!\})", text.replace("{{", "").replace("}}", "")))


def check(strict):
    texts, problems = collect()
    mistakes = list(problems) + literals_without_tr()
    template = template_entries(texts)
    if not TEMPLATE.exists() or TEMPLATE.read_text(encoding="utf-8") != render("", template, []):
        mistakes.append(f"{TEMPLATE.relative_to(ROOT)} is out of date: run tools/translations.py update")
    missing_total = 0
    for code in LANGUAGES:
        path = catalogue_path(code)
        if not path.exists():
            mistakes.append(f"{path.relative_to(ROOT)} does not exist: run tools/translations.py update")
            continue
        entries = read_catalogue(path)
        _, forms, _ = LANGUAGES[code]
        missing, fuzzy, wrong, unknown = 0, 0, 0, 0
        for text in template:
            entry = entries.get(text.key)
            if entry is None or entry.obsolete:
                unknown += 1
                continue
            if entry.fuzzy:
                fuzzy += 1
                continue
            if not any(entry.forms):
                missing += 1
                continue
            where = f"{path.relative_to(ROOT)}: \"{text.msgid}\""
            if not all(entry.forms):
                wrong += 1
                mistakes.append(f"{where}: some plural forms are empty")
                continue
            if text.plural and len(entry.forms) != forms:
                wrong += 1
                mistakes.append(f"{where}: {len(entry.forms)} plural forms, this language has {forms}")
                continue
            reference = placeholders(text.msgid)
            if text.plural:
                reference = reference | placeholders(text.plural)
            for form in entry.forms:
                found = placeholders(form)
                if text.plural:
                    ours = {k: v for k, v in found.items() if k != "n"}
                    wanted = {k: v for k, v in reference.items() if k != "n"}
                    ok = ours == wanted and all(k in reference for k in found)
                else:
                    ok = found == reference
                if not ok:
                    wrong += 1
                    mistakes.append(
                        f"{where}: placeholders {sorted(found.elements())} instead of {sorted(reference.elements())}"
                    )
                    break
            else:
                if text.msgid.count("\n") != entry.forms[0].count("\n") and "\n" in text.msgid:
                    mistakes.append(f"{where}: the line breaks do not match")
        if unknown:
            mistakes.append(f"{path.relative_to(ROOT)}: {unknown} texts are not in the file: run tools/translations.py update")
        missing_total += missing + fuzzy
        done = len(template) - missing - fuzzy - unknown
        print(f"{code}: {done}/{len(template)} translated, {missing} missing, {fuzzy} to review, {wrong} wrong")
    pseudo_text = catalogue_path(PSEUDO)
    expected = render(PSEUDO, pseudo_catalogue(template), [])
    if not pseudo_text.exists() or pseudo_text.read_text(encoding="utf-8") != expected:
        mistakes.append(f"{pseudo_text.relative_to(ROOT)} is out of date: run tools/translations.py update")
    for line in mistakes:
        print(f"error: {line}", file=sys.stderr)
    if mistakes or (strict and missing_total):
        return 1
    return 0


# ---------------------------------------------------------------- counting


def words(text):
    without = re.sub(r"\{[^{}]*\}", " ", text)
    return len([w for w in without.split() if any(c.isalpha() for c in w)])


def stats():
    texts, problems = collect()
    if problems:
        raise Mistake("\n".join(problems))
    plurals = [t for t in texts.values() if t.plural]
    from_slint = [t for t in texts.values() if any(f.endswith(".slint") for f in t.files)]
    from_rust = [t for t in texts.values() if t.rust]
    total_words = sum(words(t.msgid) + words(t.plural) for t in texts.values())
    print(f"texts: {len(texts)} ({len(plurals)} with plural forms)")
    print(f"  in the interface (.slint): {len(from_slint)}")
    print(f"  in Rust (messages, errors, tray): {len(from_rust)}")
    print(f"words to translate: {total_words} (every form of every text, placeholders not counted)")
    print(f"  per language: {total_words}; for {len(LANGUAGES)} languages: {total_words * len(LANGUAGES)}")


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("command", choices=["update", "check", "stats"])
    parser.add_argument("--strict", action="store_true", help="check: fail also when texts are missing or to review")
    args = parser.parse_args()
    try:
        if args.command == "update":
            update()
        elif args.command == "stats":
            stats()
        else:
            sys.exit(check(args.strict))
    except Mistake as error:
        print(f"error: {error}", file=sys.stderr)
        sys.exit(1)


if __name__ == "__main__":
    main()
