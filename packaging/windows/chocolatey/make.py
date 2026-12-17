#!/usr/bin/env python3
"""Writes the Chocolatey package of one OpenStentor version from the MSI files of its release.

Standard library only; runs on Linux, macOS and Windows. The package holds a nuspec and one install script:
the MSI are downloaded from the GitHub release at install time and checked against the SHA-256 written here,
nothing is embedded. Chocolatey removes an MSI by itself (automatic uninstaller), so there is no uninstall script.

    make.py --version 0.4.0 --files DIR [--out DIR]
    make.py --version 0.4.0 --files DIR --download          fetch the MSI of the GitHub release first
    make.py --version 0.4.0 --files DIR --base-url URL      installers served from URL (tests only)

The texts, the checks of the MSI and the download come from the winget generator beside it, so that the two
packages cannot disagree.
"""

import argparse
import importlib.util
import re
import sys
from pathlib import Path
from xml.sax.saxutils import escape

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "winget"))
_spec = importlib.util.spec_from_file_location("winget_make", HERE.parent / "winget" / "make.py")
winget = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(winget)

ID = "openstentor"
REPO = winget.REPO
TITLE = winget.PACKAGE_NAME
AUTHORS = winget.PUBLISHER
FILES = {"x86": "windows-i686", "x64": "windows-x86_64", "arm64": "windows-aarch64"}
NAMESPACE = "http://schemas.microsoft.com/packaging/2015/06/nuspec.xsd"
SILENT = "/qn /norestart"


def fail(message):
    sys.exit(f"make.py: {message}")


def entries(version, files, base_url, architectures):
    """Per architecture: name, address and SHA-256 of the MSI, after the same checks as the winget manifests."""
    result = {}
    for item in winget.INSTALLERS:
        arch = item["architecture"]
        if arch not in architectures:
            continue
        built = winget.installer_entries(version, files, base_url, [arch])[0]
        fields = dict(built)
        result[arch] = (fields["InstallerUrl"], fields["InstallerSha256"].lower())
    return result


def nuspec(version, tag):
    texts = winget.read_texts("en-US")
    tags = " ".join(winget.TAGS)
    repo = f"https://github.com/{REPO}"
    fields = [
        ("id", ID),
        ("version", version),
        ("title", TITLE),
        ("authors", AUTHORS),
        ("projectUrl", winget.SITE),
        ("iconUrl", f"{winget.SITE}icon.svg"),
        ("copyright", f"{AUTHORS}"),
        ("licenseUrl", f"{repo}/blob/{tag}/LICENSE"),
        ("requireLicenseAcceptance", "false"),
        ("projectSourceUrl", repo),
        ("packageSourceUrl", f"{repo}/tree/{tag}/packaging/windows/chocolatey"),
        ("docsUrl", f"{repo}/blob/{tag}/docs/install.md"),
        ("bugTrackerUrl", f"{repo}/issues"),
        ("tags", tags),
        ("summary", texts["short"]),
        ("description", texts["long"]),
        ("releaseNotes", f"{repo}/releases/tag/{tag}"),
    ]
    lines = ['<?xml version="1.0" encoding="utf-8"?>', f'<package xmlns="{NAMESPACE}">', "  <metadata>"]
    lines += [f"    <{key}>{escape(value)}</{key}>" for key, value in fields]
    lines += ["  </metadata>", "  <files>", '    <file src="tools\\**" target="tools" />', "  </files>", "</package>", ""]
    return "\n".join(lines)


def install_script(found):
    rows = []
    for arch, (url, digest) in found.items():
        rows.append(f"    '{arch}' = @{{ Url = '{url}'; Checksum = '{digest}' }}")
    table = "\n".join(rows)
    return f"""$ErrorActionPreference = 'Stop'

$installers = @{{
{table}
}}

$machine = (Get-ItemProperty 'HKLM:\\SYSTEM\\CurrentControlSet\\Control\\Session Manager\\Environment').PROCESSOR_ARCHITECTURE
if ($env:chocolateyForceX86 -eq 'true' -or -not (Get-OSArchitectureWidth -Compare 64)) {{
    $chosen = 'x86'
}} elseif ($machine -eq 'ARM64') {{
    $chosen = 'arm64'
}} else {{
    $chosen = 'x64'
}}
if (-not $installers.ContainsKey($chosen)) {{
    throw "This package has no OpenStentor installer for $chosen."
}}

$packageArgs = @{{
    packageName    = $env:ChocolateyPackageName
    fileType       = 'msi'
    url            = $installers[$chosen].Url
    checksum       = $installers[$chosen].Checksum
    checksumType   = 'sha256'
    silentArgs     = '{SILENT}'
    validExitCodes = @(0, 3010, 1641)
}}
Install-ChocolateyPackage @packageArgs
"""


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--version", required=True, help="version without the leading v, as in the file names")
    parser.add_argument("--files", required=True, type=Path, help="folder that holds the MSI (and SHA256SUMS)")
    parser.add_argument("--out", type=Path, default=Path("chocolatey-package"), help="where the folder openstentor/ is written")
    parser.add_argument("--download", action="store_true", help="fetch the files of the GitHub release into --files first")
    parser.add_argument("--base-url", help="address that serves the MSI, without trailing slash; default: the GitHub release")
    parser.add_argument("--architectures", default="x64,arm64,x86", help="comma-separated; fewer than three only to test an old version")
    args = parser.parse_args()

    version = args.version.removeprefix("v")
    if not re.match(r"^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.]+)?$", version):
        fail(f"invalid version {version!r}")
    tag = f"v{version}"
    architectures = args.architectures.split(",")
    if not architectures or any(a not in FILES for a in architectures):
        fail(f"invalid architectures {args.architectures!r}")
    if args.download:
        winget.download(version, args.files, tag, architectures)
    base_url = (args.base_url or f"https://github.com/{REPO}/releases/download/{tag}").rstrip("/")
    found = entries(version, args.files, base_url, architectures)

    target = args.out / ID
    (target / "tools").mkdir(parents=True, exist_ok=True)
    (target / f"{ID}.nuspec").write_text(nuspec(version, tag), encoding="utf-8", newline="\n")
    (target / "tools" / "chocolateyInstall.ps1").write_text(install_script(found), encoding="utf-8-sig", newline="\r\n")
    print(target)


if __name__ == "__main__":
    main()
