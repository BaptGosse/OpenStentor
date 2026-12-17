"""Draws the pictures of the Windows installers and of the MSIX package from the logo.

Usage: python3 tools/brand/installer.py (needs Pillow and ImageMagick). Writes packaging/windows/art/.
No text goes into a picture: the installers write their own words, in the language of the person."""
import pathlib
import subprocess
import tempfile

from PIL import Image

ROOT = pathlib.Path(__file__).resolve().parents[2]
LOGO = ROOT / "assets/logo"
OUT = ROOT / "packaging/windows/art"

MIST = (245, 245, 247)
PAPER = (255, 255, 255)
INK = (23, 23, 27)
VIOLET = (122, 43, 255)

_cache = {}


def master(small):
    """The mark alone at 1024 px, on a transparent ground."""
    if small not in _cache:
        svg = LOGO / ("openstentor-mark-small.svg" if small else "openstentor-mark.svg")
        with tempfile.TemporaryDirectory() as folder:
            png = pathlib.Path(folder) / "mark.png"
            subprocess.run(
                ["magick", "-background", "none", "-density", "600", str(svg), "-resize", "1024x1024", str(png)],
                check=True,
            )
            _cache[small] = Image.open(png).convert("RGBA")
    return _cache[small]


def mark(size):
    """The mark in a square of `size` px: the small drawing under 40 px, where thin bars would blur."""
    return master(size < 40).resize((size, size), Image.LANCZOS)


def plain(size, ground):
    return Image.new("RGB", size, ground)


def put(canvas, picture, x, y):
    canvas.paste(picture, (x, y), picture)


def save(image, name):
    OUT.mkdir(parents=True, exist_ok=True)
    if name.endswith(".bmp"):
        image = image.convert("RGB")
    image.save(OUT / name)


def dialog(scale):
    """The picture behind the first and the last page of the installer: 493 by 312 points."""
    width, height = 493 * scale, 312 * scale
    canvas = plain((width, height), PAPER)
    panel = 164 * scale
    canvas.paste(plain((panel, height), MIST), (0, 0))
    size = 108 * scale
    put(canvas, mark(size), (panel - size) // 2, 72 * scale)
    canvas.paste(plain((2 * scale, height), VIOLET), (panel, 0))
    return canvas


def banner(scale):
    """The strip over the inner pages: 493 by 58 points, the mark on the right."""
    width, height = 493 * scale, 58 * scale
    canvas = plain((width, height), PAPER)
    size = 40 * scale
    put(canvas, mark(size), width - size - 14 * scale, (height - size) // 2)
    return canvas


def inno_large(width, height):
    canvas = plain((width, height), MIST)
    size = round(width * 0.66)
    put(canvas, mark(size), (width - size) // 2, round(height * 0.2))
    canvas.paste(plain((max(2, width // 80), height), VIOLET), (width - max(2, width // 80), 0))
    return canvas


def inno_small(width, height):
    canvas = plain((width, height), PAPER)
    size = round(min(width, height) * 0.74)
    put(canvas, mark(size), (width - size) // 2, (height - size) // 2)
    return canvas


def tile(width, height, scale_factor, kind):
    canvas = Image.new("RGBA", (width, height), (0, 0, 0, 0))
    size = round(min(width, height) * scale_factor)
    put(canvas, mark(size), (width - size) // 2, (height - size) // 2)
    return canvas


SCALES = {100: 1.0, 125: 1.25, 150: 1.5, 200: 2.0, 400: 4.0}
TARGETS = (16, 20, 24, 30, 32, 36, 40, 44, 48, 60, 64, 72, 80, 96, 256)


def msix():
    assets = OUT / "msix"
    assets.mkdir(parents=True, exist_ok=True)
    for name, (w, h, fill) in {
        "Square44x44Logo": (44, 44, 0.86),
        "Square150x150Logo": (150, 150, 0.56),
        "Wide310x150Logo": (310, 150, 0.56),
        "SmallTile": (71, 71, 0.76),
        "LargeTile": (310, 310, 0.5),
        "StoreLogo": (50, 50, 0.86),
    }.items():
        for percent, factor in SCALES.items():
            image = tile(round(w * factor), round(h * factor), fill, name)
            image.save(assets / f"{name}.scale-{percent}.png")
    for target in TARGETS:
        for suffix, fill in (("", 0.74), ("_altform-unplated", 0.96), ("_altform-lightunplated", 0.96)):
            image = tile(target, target, fill, "Square44x44Logo")
            image.save(assets / f"Square44x44Logo.targetsize-{target}{suffix}.png")


def inno():
    """Sizes of Inno Setup for 100, 125, 150, 175, 200, 225 and 250 % screens."""
    large = ((164, 314), (192, 386), (246, 459), (273, 556), (328, 604), (355, 663), (410, 797))
    small = ((55, 58), (64, 68), (83, 80), (92, 97), (110, 106), (119, 123), (138, 140))
    for i, (w, h) in enumerate(large):
        save(inno_large(w, h), f"setup-large-{i}.bmp")
    for i, (w, h) in enumerate(small):
        save(inno_small(w, h), f"setup-small-{i}.bmp")


if __name__ == "__main__":
    save(dialog(2), "msi-dialog.bmp")
    save(banner(2), "msi-banner.bmp")
    inno()
    msix()
    save(mark(256), "mark-256.png")
    print(sorted(p.name for p in OUT.iterdir()))
