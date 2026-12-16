"""Turns a console state dump into the simulator fixture.

Only node names, property names, numbers and booleans are kept. Every string is replaced
by an invented value from this file, so nothing typed on the console can leak.

Usage: python3 -I tools/sanitize_state.py <etat.json> > crates/device/fixtures/rodecaster-pro-ii-1.7.7.json
"""

import json
import sys

PAD_ROOT = "/Application/emmc-data/pads"

SOUND_PADS = ["Applause", "Airhorn", "Laugh", "Drum roll", "Rimshot", "Crickets", "Intro", "Outro"]
SOUND_PADS += ["Jingle", "Ding", "Boo", "Cheer", "Whoosh", "Bell", "Tada", "Gong"]
EFFECT_PADS = ["Robot", "Echo", "Reverb", "Pitch up", "Megaphone", "Disguise", "Distortion", "Hall"]
MIXER_PADS = ["Censor", "Fade out", "Back channel", "Trash talk"]
TRIGGER_PADS = ["Scene", "Marker", "Chapter", "Lights"]

COLOURS = [
    "ffd43580", "ffffe600", "ff00c0e0", "fffdba0e", "ffdd1919", "ff7000ff", "ff0047ff", "ff00cbf8",
    "ff9b59d0", "ffff7eb6", "ff4dd4ac", "ff8a8aff",
]
HEADPHONE_COLOURS = ["ffd43580", "ff00c0e0", "ff7000ff", "ff4dd4ac"]
STORAGE = ["Internal", "SD card", "USB"]

FIXED = {
    ("APP", "appOutputDevice"): "",
    ("AUDIO", "rcSyncChannelAssign"): "",
    ("AUDIO", "rcSyncChannelSwap"): "",
    ("BUILD", "buildCallMeVersion"): "1.0.0",
    ("BUILD", "buildGuiVersion"): "1.7.7",
    ("BUILD", "buildMixerVersion"): "1.7.7",
    ("BUILD", "buildGuiModulesGitSha"): "0000000",
    ("BUILD", "buildMixerModulesGitSha"): "0000000",
    ("CURRENTSHOW", "currentShowName"): "Studio",
    ("CURRENTSHOW", "currentShowUUID"): "00000000000000000000000000000001",
    ("GUI", "lang"): "en",
    ("NETWORK", "wifiSSID"): "home-network",
    ("NETWORK", "wifiPSK"): "not-a-real-key",
    ("NETWORK", "ipAddress"): "192.0.2.20",
    ("NETWORK", "subnetMask"): "255.255.255.0",
    ("NETWORK", "gateway"): "192.0.2.1",
    ("NETWORK", "primaryDns"): "192.0.2.1",
    ("NETWORK", "secondaryDns"): "",
    ("NETWORK", "wifiIpAddress"): "192.0.2.20",
    ("NETWORK", "wifiSubnetMask"): "255.255.255.0",
    ("NETWORK", "wifiGateway"): "192.0.2.1",
    ("SIPADVANCED", "sipAccountUsername"): "demo-user",
    ("SIPADVANCED", "sipAccountAuthUsername"): "demo-user",
    ("SIPADVANCED", "sipAccountPassword"): "not-a-real-password",
    ("SIPADVANCED", "sipAccountDomain"): "sip.example.invalid",
    ("SIPADVANCED", "sipUnitName"): "Studio",
    ("SIPADVANCED", "sipWebPassword"): "not-a-real-password",
    ("SIPADVANCED", "sipAccountTransport"): "UDP",
    ("SIPADVANCED", "dtmfMode"): "RFC2833",
    ("SYSTEM", "systemFirmwareVersion"): "1.7.7",
    ("SYSTEM", "systemName"): "RODECaster Pro II",
    ("SYSTEM", "systemSerialNumber"): "XX0000000",
    ("SYSTEM", "updateVersion"): "1.7.7",
}

counters = {}


def nth(key):
    counters[key] = counters.get(key, -1) + 1
    return counters[key]


def pad_name(props):
    kind = props.get("padType")
    index = props.get("padIdx", 0)
    if kind == 1:
        return SOUND_PADS[nth("sound") % len(SOUND_PADS)]
    if kind == 2:
        return EFFECT_PADS[nth("effect") % len(EFFECT_PADS)]
    if kind == 3:
        return MIXER_PADS[nth("mixer") % len(MIXER_PADS)]
    if kind == 4:
        return TRIGGER_PADS[nth("trigger") % len(TRIGGER_PADS)]
    if kind == 6:
        return "Camera %d" % (index % 8 + 1)
    return ""


def invent(node, key, props, real):
    if (node, key) in FIXED:
        return FIXED[(node, key)]
    if key == "mixLevelWithAnchor":
        return "0|0"
    if node == "PAD" and key == "padName":
        return pad_name(props)
    if node == "PAD" and key == "padFilePath":
        if props.get("padType") == 1 and real:
            return "%s/%d/%s.wav" % (PAD_ROOT, props.get("padIdx", 0) + 1, "sound")
        return ""
    if node == "INPUTSOURCE" and key == "inputColour":
        return COLOURS[props.get("inputId", 0) % len(COLOURS)]
    if node == "HEADPHONE" and key == "headphoneColour":
        return HEADPHONE_COLOURS[nth("headphone") % len(HEADPHONE_COLOURS)]
    if node == "STORAGEVOLUME" and key == "storageVolumeName":
        return STORAGE[nth("storage") % len(STORAGE)]
    if node == "STREAMERXMIXPRESET" and key == "streamerXPresetName":
        return "Preset %d" % (nth("preset") + 1)
    if node == "WIFISCANRESULT" and key == "wifiScanResultSSID":
        i = nth("ssid")
        return "home-network" if i == 0 else "network-%d" % i
    return ""


def value(node, key, v, props):
    if isinstance(v, bool):
        return v
    if isinstance(v, int):
        if not -(2**31) <= v < 2**31:
            raise SystemExit("integer out of range in %s.%s" % (node, key))
        return v
    if isinstance(v, float):
        return v
    if isinstance(v, str):
        return invent(node, key, props, bool(v))
    if isinstance(v, dict) and set(v) == {"binaire"}:
        return None
    raise SystemExit("unexpected value in %s.%s" % (node, key))


def numbers(props):
    return {k: v for k, v in props.items() if isinstance(v, (bool, int, float)) and not isinstance(v, str)}


def convert(node):
    name = node["nom"]
    props = node.get("props", {})
    known = numbers(props)
    out = {"n": name}
    if props:
        out["p"] = [[k, value(name, k, v, known)] for k, v in props.items()]
    if node.get("enfants"):
        out["c"] = [convert(c) for c in node["enfants"]]
    return out


def write(node, depth, out):
    head = {k: v for k, v in node.items() if k != "c"}
    text = json.dumps(head, ensure_ascii=False, separators=(",", ":"))
    children = node.get("c")
    if not children:
        out.append("  " * depth + text)
        return
    out.append("  " * depth + text[:-1] + ',"c":[')
    for i, c in enumerate(children):
        write(c, depth + 1, out)
        if i + 1 < len(children):
            out[-1] += ","
    out.append("  " * depth + "]}")


def main():
    dump = json.load(open(sys.argv[1], encoding="utf-8"))
    root = dump.get("etat", dump)
    lines = []
    write(convert(root), 0, lines)
    sys.stdout.write("\n".join(lines) + "\n")


main()
