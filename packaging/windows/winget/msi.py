"""Reads the Property table and the summary of a Windows Installer file, with the standard library only."""

import struct

FREE, END_OF_CHAIN = 0xFFFFFFFF, 0xFFFFFFFE
DIGITS = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz._"
TABLE_MARK = "䡀"


class MsiError(Exception):
    pass


def decode_name(name):
    """Undoes the packing of the stream names of a Windows Installer database."""
    out = []
    for char in name:
        code = ord(char)
        if 0x3800 <= code < 0x4800:
            code -= 0x3800
            out.append(DIGITS[code & 0x3F] + DIGITS[code >> 6])
        elif 0x4800 <= code < 0x4840:
            out.append(DIGITS[code - 0x4800])
        else:
            out.append(char)
    return "".join(out)


class Compound:
    """A compound file (OLE) held in memory: the container of a Windows Installer package."""

    def __init__(self, data):
        if data[:8] != b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1":
            raise MsiError("not a Windows Installer file")
        shift, mini_shift = struct.unpack_from("<HH", data, 30)
        self.data = data
        self.sector = 1 << shift
        self.mini_sector = 1 << mini_shift
        (_, _, first_dir, _, self.mini_cutoff, first_mini, _, first_difat, difat_count) = struct.unpack_from(
            "<IIIIIIIII", data, 40
        )
        fat_sectors = list(struct.unpack_from("<109I", data, 76))
        per_sector = self.sector // 4
        sector = first_difat
        for _ in range(difat_count):
            entries = struct.unpack_from(f"<{per_sector}I", data, self._offset(sector))
            fat_sectors.extend(entries[:-1])
            sector = entries[-1]
        self.fat = []
        for sector in fat_sectors:
            if sector != FREE:
                self.fat.extend(struct.unpack_from(f"<{per_sector}I", data, self._offset(sector)))
        self.entries = self._directory(first_dir)
        root = self.entries[0]
        self.mini_stream = self._chain(root["start"], root["size"])
        self.mini_fat = []
        mini = self._chain(first_mini)
        self.mini_fat = list(struct.unpack_from(f"<{len(mini) // 4}I", mini, 0))

    def _offset(self, sector):
        return (sector + 1) * self.sector

    def _chain(self, start, size=None):
        parts, sector, seen = [], start, 0
        while sector < END_OF_CHAIN:
            offset = self._offset(sector)
            parts.append(self.data[offset : offset + self.sector])
            sector = self.fat[sector]
            seen += 1
            if seen > len(self.fat):
                raise MsiError("loop in the sector chain")
        joined = b"".join(parts)
        return joined if size is None else joined[:size]

    def _directory(self, first):
        raw = self._chain(first)
        entries = []
        for index in range(len(raw) // 128):
            chunk = raw[index * 128 : (index + 1) * 128]
            length = struct.unpack_from("<H", chunk, 64)[0]
            kind = chunk[66]
            if kind == 0 or length < 2:
                continue
            name = chunk[: length - 2].decode("utf-16-le")
            start = struct.unpack_from("<I", chunk, 116)[0]
            size = struct.unpack_from("<Q", chunk, 120)[0] & 0xFFFFFFFF
            entries.append({"name": name, "kind": kind, "start": start, "size": size})
        return entries

    def stream(self, name):
        for entry in self.entries:
            if entry["kind"] == 2 and decode_name(entry["name"]) == name:
                if entry["size"] < self.mini_cutoff:
                    out, sector = [], entry["start"]
                    while sector < END_OF_CHAIN:
                        offset = sector * self.mini_sector
                        out.append(self.mini_stream[offset : offset + self.mini_sector])
                        sector = self.mini_fat[sector]
                    return b"".join(out)[: entry["size"]]
                return self._chain(entry["start"], entry["size"])
        raise MsiError(f"no stream named {name!r}")


def strings(compound):
    """The string pool of the database, indexed from 1."""
    pool = compound.stream(TABLE_MARK + "_StringPool")
    blob = compound.stream(TABLE_MARK + "_StringData")
    header = struct.unpack_from("<I", pool, 0)[0]
    codepage = header & 0x7FFFFFFF
    wide_refs = bool(header & 0x80000000)
    encoding = "utf-8" if codepage in (0, 65001) else f"cp{codepage}"
    result, offset = [None], 0
    for position in range(4, len(pool), 4):
        length, _ = struct.unpack_from("<HH", pool, position)
        if length == 0 and position != 4:
            result.append("")
            continue
        result.append(blob[offset : offset + length].decode(encoding, "replace"))
        offset += length
    return result, wide_refs


def properties(compound):
    """The Property table: name to value."""
    pool, wide = strings(compound)
    stream = compound.stream(TABLE_MARK + "Property")
    width = 3 if wide else 2

    def column(index, rows):
        base = index * rows * width
        values = []
        for row in range(rows):
            raw = stream[base + row * width : base + (row + 1) * width]
            values.append(int.from_bytes(raw, "little"))
        return values

    rows = len(stream) // (2 * width)
    names, values = column(0, rows), column(1, rows)
    return {pool[name]: pool[value] for name, value in zip(names, values)}


def summary(compound):
    """The Template (platform and languages) and the Subject of the summary information."""
    data = compound.stream("\x05SummaryInformation")
    section = struct.unpack_from("<I", data, 44)[0]
    count = struct.unpack_from("<I", data, section + 4)[0]
    found = {}
    for index in range(count):
        ident, offset = struct.unpack_from("<II", data, section + 8 + index * 8)
        position = section + offset
        kind = struct.unpack_from("<I", data, position)[0]
        if kind == 30:
            length = struct.unpack_from("<I", data, position + 4)[0]
            found[ident] = data[position + 8 : position + 8 + length].split(b"\0")[0].decode("latin-1")
    return {"template": found.get(7, ""), "subject": found.get(3, "")}


def read(path):
    with open(path, "rb") as handle:
        compound = Compound(handle.read())
    return {"properties": properties(compound), **summary(compound)}
