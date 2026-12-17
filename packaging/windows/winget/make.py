#!/usr/bin/env python3
"""Writes the winget manifests of one OpenStentor version from the three MSI files of its release.

Standard library only; runs on Linux, macOS and Windows.

    make.py --version 0.4.1 --files DIR [--out DIR]
    make.py --version 0.4.1 --files DIR --download          fetch the MSI of the GitHub release first
    make.py --version 0.4.1 --files DIR --base-url URL      installers served from URL (tests only)

The product code, the upgrade code and the product version are read from each MSI, because the product
code changes with every build. The texts come from the files that already hold them: the descriptions
from the MSI language files, the rest from the site, so nothing is translated here.
"""

import argparse
import hashlib
import html
import json
import os
import re
import sys
import urllib.request
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import msi  # noqa: E402

ROOT = Path(__file__).resolve().parents[3]
IDENTIFIER = "BaptGosse.OpenStentor"
MANIFEST_VERSION = "1.28.0"
REPO = "BaptGosse/OpenStentor"
SITE = "https://openstentor.baptgosse.eu/"
PUBLISHER = "OpenStentor contributors"
PACKAGE_NAME = "OpenStentor"
MONIKER = "openstentor"
MINIMUM_WINDOWS = "10.0.0.0"
DEFAULT_LOCALE = "en-US"
LOCALES = ["en-US", "fr-FR", "de-DE", "nl-NL", "it-IT", "es-ES", "zh-CN", "ru-RU", "da-DK"]
SITE_LANGUAGE = {loc: loc.split("-")[0] for loc in LOCALES}
TAGS = ["audio", "companion", "console", "mixer", "open-source", "podcast", "recording", "rodecaster", "soundboard", "streaming"]
INSTALLERS = [
    {"architecture": "x64", "file": "windows-x86_64", "template": "x64"},
    {"architecture": "arm64", "file": "windows-aarch64", "template": "Arm64"},
    {"architecture": "x86", "file": "windows-i686", "template": "Intel"},
]
SCHEMA = "# yaml-language-server: $schema=https://aka.ms/winget-manifest.{kind}.{version}.schema.json"


def fail(message):
    sys.exit(f"make.py: {message}")


def read_literal(source, key, path):
    """The string written after `key:` in a TypeScript object, with its template placeholders filled."""
    match = re.search(r"^\t" + key + r":\s*(?:\n\s*)?(`(?:[^`\\]|\\.)*`|'(?:[^'\\]|\\.)*')", source, re.M)
    if not match:
        fail(f"{path}: no `{key}` text")
    text = match.group(1)[1:-1]
    text = text.replace("${NAME}", PACKAGE_NAME).replace("${COMPATIBLE}", "RØDECaster Pro II")
    text = re.sub(r"\\(.)", r"\1", text).replace(" ", " ")
    if "${" in text:
        fail(f"{path}: `{key}` has a placeholder that this script does not know")
    return text


def read_texts(locale):
    """Short description, description and the sentences about independence, in one language."""
    lang = SITE_LANGUAGE[locale]
    base = ROOT / "site/src/lib/lang" / lang
    home = (base / "home.ts").read_text(encoding="utf-8")
    guides = (base / "guides.ts").read_text(encoding="utf-8")
    wxl = (ROOT / "packaging/windows/loc" / f"{locale}.wxl").read_text(encoding="utf-8")
    summary = re.search(r'Id="SummaryDescription" Value="([^"]*)"', wxl)
    if not summary:
        fail(f"{locale}.wxl: no SummaryDescription")
    summary = html.unescape(summary.group(1)).replace("RODECaster", "RØDECaster")
    note = read_literal(home, "note", f"{lang}/home.ts")
    plain = read_literal(home, "plain", f"{lang}/home.ts")
    legal = read_literal(guides, "independence", f"{lang}/guides.ts")
    limits = read_literal(home, "description", f"{lang}/home.ts")
    cut = limits.find("Windows")
    if cut < 0:
        fail(f"{lang}/home.ts: the description does not say how Windows was tried")
    stop = "。" if lang == "zh" else "."
    glue = "" if lang == "zh" else " "
    short = f"{summary}{stop}{glue}{note}"
    if len(short) > 256:
        fail(f"{locale}: the short description is {len(short)} characters, 256 at most")
    return {"short": short, "long": f"{plain}{glue}{limits[cut:]}{glue}{legal}"}


PLAIN = re.compile(r"^[A-Za-z0-9][A-Za-z0-9 _./+@()-]*[A-Za-z0-9)]$|^[A-Za-z0-9]$")


def scalar(value):
    text = str(value)
    if PLAIN.match(text) or re.match(r"^https?://[^\s#'\"]+$", text):
        return text
    if text.startswith("{") and "'" not in text:
        return f"'{text}'"
    return json.dumps(text, ensure_ascii=False)


def dump(items, indent=0):
    """A small YAML writer for the shapes of a manifest: mappings, lists of scalars, lists of mappings."""
    pad = " " * indent
    lines = []
    for key, value in items:
        if isinstance(value, dict):
            lines.append(f"{pad}{key}:")
            lines.extend(dump(list(value.items()), indent + 2))
        elif isinstance(value, list):
            lines.append(f"{pad}{key}:")
            for entry in value:
                if isinstance(entry, list):
                    first, *rest = dump(entry, indent + 2)
                    lines.append(f"{pad}- {first.lstrip()}")
                    lines.extend(rest)
                else:
                    lines.append(f"{pad}- {scalar(entry)}")
        else:
            lines.append(f"{pad}{key}: {scalar(value)}")
    return lines


def sha256(path):
    digest = hashlib.sha256()
    with open(path, "rb") as handle:
        for block in iter(lambda: handle.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest().upper()


def download(version, files, tag, architectures):
    files.mkdir(parents=True, exist_ok=True)
    names = [f"openstentor-{version}-{item['file']}.msi" for item in INSTALLERS if item["architecture"] in architectures]
    names.append("SHA256SUMS")
    for name in names:
        target = files / name
        if target.exists():
            continue
        url = f"https://github.com/{REPO}/releases/download/{tag}/{name}"
        print(f"download {url}", file=sys.stderr)
        with urllib.request.urlopen(url, timeout=120) as response, open(target, "wb") as out:
            for block in iter(lambda: response.read(1 << 20), b""):
                out.write(block)


def release_date(tag):
    request = urllib.request.Request(f"https://api.github.com/repos/{REPO}/releases/tags/{tag}")
    token = os.environ.get("GH_TOKEN") or os.environ.get("GITHUB_TOKEN")
    if token:
        request.add_header("Authorization", f"Bearer {token}")
    try:
        with urllib.request.urlopen(request, timeout=30) as response:
            return json.load(response)["published_at"][:10]
    except (OSError, KeyError, ValueError):
        return None


def installer_entries(version, files, base_url, architectures):
    sums = {}
    sums_file = files / "SHA256SUMS"
    if sums_file.exists():
        for line in sums_file.read_text(encoding="utf-8").splitlines():
            parts = line.split()
            if len(parts) == 2:
                sums[parts[1].lstrip("*")] = parts[0].upper()
    numeric = re.split(r"[-+~]", version)[0]
    entries = []
    for item in INSTALLERS:
        if item["architecture"] not in architectures:
            continue
        name = f"openstentor-{version}-{item['file']}.msi"
        path = files / name
        if not path.exists():
            fail(f"{path} is missing")
        info = msi.read(path)
        props = info["properties"]
        for key in ("ProductCode", "UpgradeCode", "ProductVersion", "ProductName", "Manufacturer"):
            if not props.get(key):
                fail(f"{name}: no {key} in the Property table")
        if not info["template"].startswith(item["template"] + ";"):
            fail(f"{name}: built for {info['template']!r}, expected {item['template']}")
        if props["ProductVersion"] != numeric:
            fail(f"{name}: ProductVersion {props['ProductVersion']} is not {numeric}")
        if props["ProductName"] != PACKAGE_NAME or props["Manufacturer"] != PUBLISHER:
            fail(f"{name}: the name or the manufacturer of the MSI changed; update this script and the manifests")
        digest = sha256(path)
        if name in sums and sums[name] != digest:
            fail(f"{name}: SHA-256 {digest} differs from SHA256SUMS ({sums[name]})")
        entries.append(
            [
                ("Architecture", item["architecture"]),
                ("InstallerUrl", f"{base_url}/{name}"),
                ("InstallerSha256", digest),
                ("ProductCode", props["ProductCode"]),
                (
                    "AppsAndFeaturesEntries",
                    [
                        [
                            ("DisplayName", props["ProductName"]),
                            ("Publisher", props["Manufacturer"]),
                            ("DisplayVersion", props["ProductVersion"]),
                            ("ProductCode", props["ProductCode"]),
                            ("UpgradeCode", props["UpgradeCode"]),
                            ("InstallerType", "wix"),
                        ]
                    ],
                ),
            ]
        )
    return entries


def write(path, kind, items):
    header = SCHEMA.format(kind=kind, version=MANIFEST_VERSION)
    lines = [header, ""] + dump(items) + [f"ManifestType: {kind}", f"ManifestVersion: {MANIFEST_VERSION}", ""]
    path.write_text("\n".join(lines), encoding="utf-8", newline="\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--version", required=True, help="version without the leading v, as in the file names")
    parser.add_argument("--files", required=True, type=Path, help="folder that holds the three MSI (and SHA256SUMS)")
    parser.add_argument("--out", type=Path, default=Path("winget-manifests"), help="where manifests/b/BaptGosse/... is written")
    parser.add_argument("--download", action="store_true", help="fetch the files of the GitHub release into --files first")
    parser.add_argument("--base-url", help="address that serves the MSI, without trailing slash; default: the GitHub release")
    parser.add_argument("--architectures", default="x64,arm64,x86", help="comma-separated; fewer than three only to test an old version")
    parser.add_argument("--release-date", help="YYYY-MM-DD; with --download, the date of the release when omitted")
    args = parser.parse_args()

    version = args.version.removeprefix("v")
    if not re.match(r"^[0-9]+\.[0-9]+\.[0-9]+([-+~][0-9A-Za-z.+~-]+)?$", version):
        fail(f"invalid version {version!r}")
    tag = f"v{version}"
    architectures = args.architectures.split(",")
    if not architectures or any(a not in {i["architecture"] for i in INSTALLERS} for a in architectures):
        fail(f"invalid architectures {args.architectures!r}")
    if args.download:
        download(version, args.files, tag, architectures)
    base_url = (args.base_url or f"https://github.com/{REPO}/releases/download/{tag}").rstrip("/")
    date = args.release_date or (release_date(tag) if args.download and not args.base_url else None)
    if date and not re.match(r"^\d{4}-\d{2}-\d{2}$", date):
        fail(f"invalid date {date!r}")

    target = args.out / "manifests" / IDENTIFIER[0].lower() / IDENTIFIER.split(".")[0] / IDENTIFIER.split(".")[1] / version
    target.mkdir(parents=True, exist_ok=True)

    common = [("PackageIdentifier", IDENTIFIER), ("PackageVersion", version)]
    write(target / f"{IDENTIFIER}.yaml", "version", common + [("DefaultLocale", DEFAULT_LOCALE)])

    installer = common + [
        ("MinimumOSVersion", MINIMUM_WINDOWS),
        ("InstallerType", "wix"),
        ("Scope", "machine"),
        ("InstallModes", ["interactive", "silent", "silentWithProgress"]),
        ("InstallerSwitches", {"Silent": "/quiet /norestart", "SilentWithProgress": "/passive /norestart"}),
        ("UpgradeBehavior", "install"),
        ("Commands", ["openstentor"]),
    ]
    if date:
        installer.append(("ReleaseDate", date))
    installer.append(("Installers", installer_entries(version, args.files, base_url, architectures)))
    write(target / f"{IDENTIFIER}.installer.yaml", "installer", installer)

    for locale in LOCALES:
        texts = read_texts(locale)
        items = common + [("PackageLocale", locale), ("Publisher", PUBLISHER)]
        if locale == DEFAULT_LOCALE:
            items += [
                ("PublisherUrl", f"https://github.com/{REPO}"),
                ("PublisherSupportUrl", f"https://github.com/{REPO}/blob/main/SUPPORT.md"),
                ("PrivacyUrl", f"https://github.com/{REPO}/blob/main/README.md#privacy"),
                ("Author", PUBLISHER),
            ]
        items.append(("PackageName", PACKAGE_NAME))
        if locale == DEFAULT_LOCALE:
            items += [
                ("PackageUrl", SITE),
                ("License", "MPL-2.0"),
                ("LicenseUrl", f"https://github.com/{REPO}/blob/{tag}/LICENSE"),
            ]
        items += [("ShortDescription", texts["short"]), ("Description", texts["long"])]
        if locale == DEFAULT_LOCALE:
            items += [("Moniker", MONIKER), ("Tags", TAGS), ("ReleaseNotesUrl", f"https://github.com/{REPO}/releases/tag/{tag}")]
            write(target / f"{IDENTIFIER}.locale.{locale}.yaml", "defaultLocale", items)
        else:
            write(target / f"{IDENTIFIER}.locale.{locale}.yaml", "locale", items)
    print(target)


if __name__ == "__main__":
    main()
