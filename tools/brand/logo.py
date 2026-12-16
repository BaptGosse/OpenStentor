"""Writes the logos that carry the name, from the mark and the Radio Canada typeface.

Usage: python3 tools/brand/logo.py (needs fonttools)."""
import pathlib
import re

from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont

NAME = "OpenStentor"
ROOT = pathlib.Path(__file__).resolve().parents[2]
LOGO = ROOT / "assets/logo"
TRACKING = -0.022

mark = re.sub(r"</?svg[^>]*>", "", (LOGO / "openstentor-mark.svg").read_text()).strip()
font = TTFont(ROOT / "crates/ui/ui/fonts/RadioCanada.ttf")
font = instantiateVariableFont(
    font, {a.axisTag: 700 if a.axisTag == "wght" else a.defaultValue for a in font["fvar"].axes}
)
glyphs, codes, units = font.getGlyphSet(), font.getBestCmap(), font["head"].unitsPerEm


def word(size, x, baseline):
    """The name as one path, and where it ends."""
    scale, out = size / units, ""
    for letter in NAME:
        glyph = codes[ord(letter)]
        pen = SVGPathPen(glyphs, ntos=lambda v: f"{v:.1f}".rstrip("0").rstrip("."))
        glyphs[glyph].draw(TransformPen(pen, (scale, 0, 0, -scale, x, baseline)))
        out += pen.getCommands()
        x += glyphs[glyph].width * scale + TRACKING * size
    return out, x - TRACKING * size


def save(name, width, height, body):
    svg = f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width:.0f} {height:.0f}">{body}</svg>\n'
    (LOGO / name).write_text(svg)


for tone, ink in (("light", "#111111"), ("dark", "#ffffff")):
    path, end = word(330, 588, 370)
    save(f"openstentor-horizontal-{tone}-background.svg", end + 24, 512, f'{mark}<path fill="{ink}" d="{path}"/>')
    end = word(200, 0, 0)[1]
    width = max(end, 512) + 48
    path = word(200, (width - end) / 2, 690)[0]
    left = (width - 512) / 2
    save(
        f"openstentor-stacked-{tone}-background.svg",
        width,
        752,
        f'<g transform="translate({left:.0f} 0)">{mark}</g><path fill="{ink}" d="{path}"/>',
    )
