#!/usr/bin/env python3
"""Checks a package folder (or a .nupkg) against the rules of the Chocolatey package validator that can run offline.

Standard library only. The validator of community.chocolatey.org stays the reference; this covers the
requirements (CPMR0001 to CPMR0032, CPMR0071 to CPMR0076) and the guidelines that apply to this package.
Rules that need the repository (name already taken, versions) cannot be checked here.

    validate.py PACKAGE_DIR_OR_NUPKG
"""

import re
import sys
import zipfile
from pathlib import Path
from xml.etree import ElementTree

BINARY = re.compile(r"\.(exe|msi|dll|zip|7z|msu|cab|nupkg)$", re.I)
INTERNAL = re.compile(r"(^|/)(\.git|\.svn|\.hg|\.gitignore|\.gitattributes|\.DS_Store|Thumbs\.db|\.nobackup)(/|$)|\.(nupkg|orig|rej)$")


def load(path):
    """Name to bytes of every file of the package."""
    if path.is_file():
        with zipfile.ZipFile(path) as archive:
            return {name: archive.read(name) for name in archive.namelist() if not name.endswith("/")}
    return {str(p.relative_to(path)).replace("\\", "/"): p.read_bytes() for p in sorted(path.rglob("*")) if p.is_file()}


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    files = load(Path(sys.argv[1]))
    problems = []

    def need(ok, rule, text):
        if not ok:
            problems.append(f"{rule}: {text}")

    specs = [n for n in files if n.endswith(".nuspec") and "/" not in n]
    need(len(specs) == 1, "package", f"expected one nuspec at the root, found {specs}")
    if len(specs) != 1:
        return finish(problems)
    raw = files[specs[0]]
    try:
        text = raw.decode("utf-8")
    except UnicodeDecodeError:
        text = ""
        need(False, "CPMR0054", "the nuspec is not UTF-8")
    root = ElementTree.fromstring(raw)
    # `choco pack` writes the nuspec again with the namespace of the oldest format that can hold it.
    space = root.tag[: root.tag.index("}") + 1] if root.tag.startswith("{") else ""
    meta = root.find(f"{space}metadata")
    need(meta is not None, "package", "the nuspec has no metadata")
    if meta is None:
        return finish(problems)

    def field(name):
        node = meta.find(f"{space}{name}")
        return (node.text or "").strip() if node is not None else ""

    ident, description = field("id"), field("description")
    need(specs[0] == f"{ident}.nuspec", "package", "the nuspec is not named after the id")
    need(ident == ident.lower() and re.match(r"^[a-z0-9][a-z0-9-]*$", ident), "naming", "the id must be lowercase, with hyphens only")
    need("chocolatey" not in ident and not ident.endswith(".config"), "CPMR0029", "forbidden word or suffix in the id")
    need(len(ident) <= 25 or "-" in ident, "CPMR0069", "long id without a dash")
    need(len(field("copyright")) >= 4, "CPMR0001", "copyright shorter than 4 characters")
    need(description, "CPMR0002", "no description")
    need(len(description) >= 30, "CPMR0032", "description shorter than 30 characters")
    need(len(description) <= 4000, "CPMR0026", "description longer than 4000 characters")
    need(not re.search(r"^#{1,6}[^ #]", description, re.M), "CPMR0030", "invalid Markdown heading")
    need(field("licenseUrl"), "CPMR0007", "no licenseUrl")
    need(field("requireLicenseAcceptance").lower() != "true", "CPMR0007", "requireLicenseAcceptance is true without a LICENSE in the package")
    need(field("projectUrl"), "CPMR0009", "no projectUrl")
    need("," not in field("tags"), "CPMR0014", "commas in the tags")
    need(field("tags"), "CPMR0023", "no tags")
    need("chocolatey" not in field("tags").lower(), "CPMR0048", "the tag chocolatey")
    need(not re.search(r"\$\{|\{\{|__[A-Z_]+__|TODO|DELETE", text), "CPMR0019", "a templated value is left in the nuspec")
    need(not re.search(r"[\w.+-]+@[\w-]+\.[\w.-]+", text), "CPMR0020", "an e-mail address in the nuspec")
    need(not re.search(r"-(alpha|beta|rc|pre)", ident), "CPMR0024", "prerelease marker in the id")
    icon = field("iconUrl")
    need(icon, "CPMR0033", "no iconUrl")
    need("raw.githubusercontent.com" not in icon and "github.com" not in icon.split("/")[2:3], "CPMR0076", "icon on a raw GitHub address")
    need(icon.lower().endswith((".png", ".svg")), "CPMR0058", "icon is neither PNG nor SVG")
    need(field("licenseUrl") != field("projectUrl"), "CPMR0038", "licenseUrl equals projectUrl")
    need(field("projectSourceUrl") != field("projectUrl"), "CPMR0041", "projectSourceUrl equals projectUrl")
    for name, rule in (("packageSourceUrl", "CPMR0040"), ("releaseNotes", "CPMR0042"), ("summary", "CPMR0047"), ("title", "CPMR0049")):
        need(field(name), rule, f"no {name}")
    need(field("title") != ident, "CPMR0050", "title equals id")
    for name in ("projectUrl", "iconUrl", "licenseUrl", "projectSourceUrl", "packageSourceUrl", "docsUrl", "bugTrackerUrl"):
        value = field(name)
        need(not value or re.match(r"^https://[^\s]+$", value), "CPMR0056", f"{name} is not a valid https address")
    need(re.search(r"\b(independent|not affiliated)\b", description, re.I), "policy", "the description must say that the project is independent")

    scripts = {n: files[n].decode("utf-8-sig") for n in files if n.lower().endswith(".ps1")}
    need("tools/chocolateyInstall.ps1" in scripts, "CPMR0003", "tools/chocolateyInstall.ps1 is missing or misnamed")
    for name in files:
        need(not BINARY.search(name), "CPMR0060", f"{name}: a program is embedded; download it instead")
        need(not INTERNAL.search(name), "CPMR0004", f"{name}: internal, source control or OS file")
        need(name == specs[0] or name.startswith("tools/") or name.startswith(("_rels/", "package/", "[Content_Types]")), "package", f"{name}: outside tools/")
        need("content" not in name.split("/")[:1], "package", "a folder named content")
    need(len([n for n in scripts if "install" in n.lower() and "uninstall" not in n.lower()]) <= 3, "CPMR0051", "more than 3 install scripts")
    for name, body in scripts.items():
        lines = [l for l in body.splitlines() if l.strip()]
        need(len(lines) <= 200, "CPMR0043", f"{name}: script too long")
        need(not re.search(r"^\s*#", body, re.M), "CPMR0022", f"{name}: comments (the template ones must be removed)")
        need(not re.search(r"\bchoco(latey)?\s+(install|upgrade|uninstall|pin|list)\b", body, re.I), "CPMR0010", f"{name}: calls a choco command")
        need("Import-Module" not in body, "CPMR0011", f"{name}: imports a module")
        need("$installArguments" not in body and "$packageParameters" not in body, "CPMR0016", f"{name}: uses installation arguments")
        need("Start-Process" not in body and "msiexec" not in body.lower(), "CPMR0046", f"{name}: Start-Process or msiexec")
        need("Install-ChocolateyDesktopLink" not in body, "CPMR0044", f"{name}: desktop link helper")
        need(not re.search(r"Write-Chocolatey", body), "CPMR0045", f"{name}: Write-Chocolatey*")
        need("fosshub" not in body.lower(), "CPMR0028", f"{name}: downloads from FossHub")
        need("github.com" not in body or "/files/" not in body, "CPMR0075", f"{name}: GitHub comment asset")
        for url in re.findall(r"Url\s*=\s*'([^']+)'", body):
            need(url.startswith(("https://", "http://127.0.0.1")), "download", f"{name}: {url} is not https")
        if "Install-ChocolateyPackage" in body or "Install-ChocolateyZipPackage" in body:
            need("checksum" in body.lower() and "sha256" in body.lower(), "CPMR0027", f"{name}: downloads without a SHA-256 checksum")
            for digest in re.findall(r"Checksum\s*=\s*'([^']*)'", body):
                need(re.match(r"^[0-9a-f]{64}$", digest), "CPMR0073", f"{name}: checksum {digest!r} is not a SHA-256")
    return finish(problems)


def finish(problems):
    for line in problems:
        print(line)
    print(f"{len(problems)} problem(s)")
    sys.exit(1 if problems else 0)


main()
