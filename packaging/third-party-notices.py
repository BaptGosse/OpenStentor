#!/usr/bin/env python3
"""Writes the notices of the third-party code that a package of OpenStentor contains.

Usage: third-party-notices.py OUTPUT [TARGET...]     (TARGET: a Rust target, by default this computer)

The crates are those Cargo links into the programs for these targets; their texts are read from the
sources Cargo already has, downloaded or vendored. Nothing has to be installed but Python and Cargo. A
crate without any licence text stops the packaging, unless its project is in EXCEPTIONS below.
"""

import json
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
TEXTS = ROOT / "packaging" / "licences"
PROGRAMS = ["-p", "openstentor", "-p", "openstentor-device"]

# Projects that publish crates without their licence text. The text was taken from the repository of the
# project, or is the one its manifest names.
EXCEPTIONS = {
    "https://github.com/AccessKit/accesskit": ["accesskit.txt", "apache-2.0.txt"],
    "https://github.com/DioxusLabs/taffy": ["taffy.txt"],
    "https://github.com/DoumanAsh/clipboard-win": ["clipboard-win.txt"],
    "https://github.com/madsmtm/objc2": ["objc2.txt"],
    "https://github.com/nical/lyon": ["lyon.txt"],
    "https://github.com/rustaudio/sample.git": ["dasp.txt"],
    "http://github.com/SSheldon/rust-dispatch": ["dispatch.txt"],
}

# What is in the programs without being a crate.
OTHERS = [
    ("Rust standard library", "MIT OR Apache-2.0", "https://github.com/rust-lang/rust", TEXTS / "rust.txt"),
    (
        "Radio Canada, the typeface",
        "OFL-1.1",
        "https://github.com/cbcrc/radiocanadafonts",
        ROOT / "crates" / "ui" / "ui" / "fonts" / "OFL.txt",
    ),
    (
        "rodecaster-protocol, followed by the USB framing",
        "MIT",
        "https://github.com/Yeradon/rodecaster-protocol",
        TEXTS / "rodecaster-protocol.txt",
    ),
]

LICENCE_FILE = re.compile(r"^(un)?licen[cs]e|^copying|^copyright|^notice|^patents", re.IGNORECASE)
NOT_A_TEXT = {".rs", ".toml", ".json", ".html", ".py", ".sh", ".yml", ".yaml"}
# Licences offered as a choice and not taken: Slint is used under its royalty-free licence.
NOT_CHOSEN = re.compile(r"^(GPL-3|LicenseRef-Slint-Software)", re.IGNORECASE)


def cargo(*arguments):
    result = subprocess.run(["cargo", *arguments], cwd=ROOT, stdout=subprocess.PIPE, encoding="utf-8")
    if result.returncode != 0:
        sys.exit(f"third-party-notices: cargo {arguments[0]} failed")
    return result.stdout


def host():
    result = subprocess.run(["rustc", "-vV"], check=True, stdout=subprocess.PIPE, encoding="utf-8")
    return re.search(r"^host: (\S+)", result.stdout, re.MULTILINE)[1]


def linked_crates(target):
    """The crates from elsewhere that are linked into the programs, as Cargo describes them."""
    metadata = json.loads(cargo("metadata", "--locked", "--format-version", "1", "--filter-platform", target))
    known = {(p["name"], p["version"]): p for p in metadata["packages"]}
    tree = cargo(
        "tree", "--locked", *PROGRAMS, "--edges", "normal,no-proc-macro", "--target", target,
        "--prefix", "none", "--format", "{p}",
    )  # fmt: skip
    names = {tuple(line.split()[:2]) for line in tree.splitlines() if line.strip()}
    crates = {(name, version.removeprefix("v")) for name, version in names}
    return {crate: known[crate] for crate in crates if known[crate]["source"] is not None}


def licence_texts(package):
    folder = pathlib.Path(package["manifest_path"]).parent
    files = {f for f in folder.iterdir() if f.is_file() and LICENCE_FILE.match(f.name)}
    for inside in folder.iterdir():
        if inside.is_dir() and LICENCE_FILE.match(inside.name):
            files |= {f for f in inside.rglob("*") if f.is_file() and not NOT_CHOSEN.match(f.name)}
    if package["license_file"]:
        files.add(folder / package["license_file"])
    files = sorted(f for f in files if f.suffix.lower() not in NOT_A_TEXT and f.is_file())
    if not files:
        files = [TEXTS / name for name in EXCEPTIONS.get(package["repository"], [])]
    return [read(f) for f in files]


def read(file):
    text = file.read_text(encoding="utf-8", errors="replace").replace("\r\n", "\n").strip("\n")
    if not text.strip():
        sys.exit(f"third-party-notices: {file} is empty")
    return text


def main():
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    output, targets = pathlib.Path(sys.argv[1]), sys.argv[2:] or [host()]
    crates = {}
    for target in targets:
        crates.update(linked_crates(target))

    numbers, texts, parts, missing = {}, [], [], []

    def add(name, licence, source, found):
        places = []
        for text in found:
            key = " ".join(text.split())
            if key not in numbers:
                texts.append(text)
                numbers[key] = len(texts)
            places.append(numbers[key])
        references = ", ".join(str(n) for n in sorted(set(places)))
        parts.append(f"{name}\n    {licence}; text {references}\n    {source}")

    for name, licence, source, file in OTHERS:
        add(name, licence, source, [read(file)])
    for (name, version), package in sorted(crates.items()):
        found = licence_texts(package)
        licence = package["license"] or "see the text"
        if not found:
            missing.append(f"  {name} {version} ({licence}), {package['repository']}")
            continue
        source = package["repository"] or package["homepage"] or f"https://crates.io/crates/{name}"
        add(f"{name} {version}", licence, source, found)
    if missing:
        sys.exit(
            "third-party-notices: no licence text was found for these crates. Put the one of their project in "
            "packaging/licences and name it in EXCEPTIONS:\n" + "\n".join(missing)
        )

    line = "=" * 80
    body = [
        "Third-party notices of OpenStentor",
        "",
        "OpenStentor is under the Mozilla Public License 2.0, in the file LICENSE. Its programs contain the",
        "software below, each under its own licence. Slint is used under its royalty-free licence 2.0. The",
        "sources of every component are at the address given with it.",
        "",
        *(f"{part}\n" for part in parts),
        *(f"{line}\nText {n}\n{line}\n\n{text}\n" for n, text in enumerate(texts, 1)),
    ]
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text("\n".join(body), encoding="utf-8", newline="\n")
    print(f"{output}: {len(parts)} components, {len(texts)} texts for {', '.join(targets)}", file=sys.stderr)


main()
