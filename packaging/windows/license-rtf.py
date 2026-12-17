"""Writes the licence as the RTF file the installer shows. Usage: license-rtf.py LICENSE OUTPUT."""
import sys


def escape(text):
    out = []
    for char in text:
        if char in "\\{}":
            out.append("\\" + char)
        elif char == "\n":
            out.append("\\par\n")
        elif ord(char) > 126:
            code = ord(char)
            out.append(f"\\u{code if code < 32768 else code - 65536}?")
        else:
            out.append(char)
    return "".join(out)


licence = open(sys.argv[1], encoding="utf-8").read().replace("\r\n", "\n")
header = "{\\rtf1\\ansi\\ansicpg1252\\deff0{\\fonttbl{\\f0\\fswiss Segoe UI;}}\\viewkind4\\uc1\\pard\\f0\\fs20\n"
with open(sys.argv[2], "w", encoding="ascii") as out:
    out.write(header + escape(licence) + "}\n")
