#!/usr/bin/env python3
"""Checks a folder of manifests against the JSON schemas of winget-cli.

Needs `pip install jsonschema pyyaml`. `winget validate` on Windows stays the reference; this
catches the same mistakes on Linux, before the files go anywhere.

    validate.py MANIFEST_DIR [SCHEMA_DIR]

The schemas are downloaded into SCHEMA_DIR (default: the temporary folder) the first time.
"""

import json
import re
import sys
import tempfile
import urllib.request
from pathlib import Path

import jsonschema
import yaml

BASE = "https://raw.githubusercontent.com/microsoft/winget-cli/master/schemas/JSON/manifests/v{v}/manifest.{kind}.{v}.json"


class Plain(yaml.SafeLoader):
    """Leaves dates as text, as the winget client does."""


Plain.yaml_implicit_resolvers = {
    key: [(tag, rx) for tag, rx in resolvers if tag != "tag:yaml.org,2002:timestamp"]
    for key, resolvers in yaml.SafeLoader.yaml_implicit_resolvers.items()
}


def schema(kind, version, cache):
    path = cache / f"manifest.{kind}.{version}.json"
    if not path.exists():
        with urllib.request.urlopen(BASE.format(v=version, kind=kind), timeout=60) as response:
            path.write_bytes(response.read())
    return json.loads(path.read_text(encoding="utf-8"))


def main():
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    folder = Path(sys.argv[1])
    cache = Path(sys.argv[2]) if len(sys.argv) > 2 else Path(tempfile.gettempdir())
    cache.mkdir(parents=True, exist_ok=True)
    files = sorted(folder.glob("*.yaml"))
    if not files:
        sys.exit(f"no manifest in {folder}")
    problems = 0
    identifiers, versions = set(), set()
    for path in files:
        text = path.read_text(encoding="utf-8")
        data = yaml.load(text, Loader=Plain)
        kind, version = data["ManifestType"], data["ManifestVersion"]
        header = f"# yaml-language-server: $schema=https://aka.ms/winget-manifest.{kind}.{version}.schema.json"
        if text.splitlines()[0] != header:
            print(f"{path.name}: the first line is not the schema header")
            problems += 1
        identifiers.add(data["PackageIdentifier"])
        versions.add(str(data["PackageVersion"]))
        expected = {"version": "", "installer": ".installer", "defaultLocale": f".locale.{data.get('PackageLocale')}", "locale": f".locale.{data.get('PackageLocale')}"}[kind]
        if path.name != f"{data['PackageIdentifier']}{expected}.yaml":
            print(f"{path.name}: the name does not follow the identifier and the type")
            problems += 1
        validator = jsonschema.Draft7Validator(schema(kind, version, cache), format_checker=jsonschema.FormatChecker())
        for error in sorted(validator.iter_errors(data), key=lambda e: list(e.path)):
            where = "/".join(str(p) for p in error.path)
            print(f"{path.name}: {where}: {error.message}")
            problems += 1
        if kind == "defaultLocale" and len(data.get("Tags", [])) > 16:
            print(f"{path.name}: more than 16 tags")
            problems += 1
    if len(identifiers) != 1 or len(versions) != 1:
        print("the files disagree on the identifier or the version")
        problems += 1
    for part in folder.resolve().parts[-1:]:
        if part != next(iter(versions)):
            print(f"the folder {part} is not the version {next(iter(versions))}")
            problems += 1
    if not re.match(r"^[^.]+\.[^.]+$", next(iter(identifiers))):
        print("the identifier has not the form Publisher.Package")
        problems += 1
    print(f"{len(files)} files, {problems} problem(s)")
    sys.exit(1 if problems else 0)


main()
