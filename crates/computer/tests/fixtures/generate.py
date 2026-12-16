#!/usr/bin/env python3
"""Builds the anonymised pw-dump fixtures from a recorded `pw-dump` of a console in dynamic mode.

Usage: python3 -I generate.py <pw-dump.json> <output-dir> <replacements.tsv>

The replacements file lists every identifying text of the recording (serial, user, host, Bluetooth
address and name, titles), one `real<TAB>replacement` per line. Keep it out of the repository.

Everything that identifies a person or a machine is replaced (serial, user, host, Bluetooth
address and name, window titles). Objects the model does not read (ports, clients, modules,
factories, profiler, MIDI, video) are dropped. Applications, the hand-made combined source and the
update sequences are synthetic and added on top of the recorded graph.
"""
import copy
import json
import re
import sys

def load_replacements(path):
    """Reads `real value<TAB>replacement` lines from a private file, which is never committed."""
    with open(path, encoding="utf-8") as f:
        return [tuple(line.rstrip("\n").split("\t", 1)) for line in f if "\t" in line]


REPLACEMENTS = []
KEEP_CLASS = re.compile(r"^(Audio/(Sink|Source)(/Internal)?|Stream/(Input|Output)/Audio(/Internal)?)$")
DROP_NODE_NAMES = {"Vinyle", "Vinyle-entree"}
SERIAL = "TESTSERIAL0"
CONSOLE = f"alsa_input.usb-R__DE_RODECaster_Pro_II_{SERIAL}-00.HiFi__"
SINK = f"alsa_output.usb-R__DE_RODECaster_Pro_II_{SERIAL}-00.HiFi__"


def scrub(text):
    for old, new in REPLACEMENTS:
        text = text.replace(old, new)
    return text


def trim_node(o):
    params = o["info"].get("params", {})
    keep = ("volume", "mute", "channelVolumes")
    props = [{k: v for k, v in e.items() if k in keep} for e in params.get("Props", [])[:1]]
    o["info"]["params"] = {"Props": props} if props else {}
    for k in ("change-mask", "max-input-ports", "max-output-ports", "n-input-ports", "n-output-ports"):
        o["info"].pop(k, None)
    return o


def trim_device(o):
    params = o["info"].get("params", {})
    o["info"]["params"] = {k: v for k, v in params.items() if k in ("Profile", "EnumProfile")}
    o["info"].pop("change-mask", None)
    return o


def base(live):
    kept, ids = [], set()
    for o in live:
        t = o["type"].split(":")[-1]
        if t == "Core":
            p = o["info"]["props"]
            o["info"] = {"cookie": o["info"]["cookie"], "version": o["info"]["version"], "name": "pipewire-0",
                         "props": {"core.name": "pipewire-0", "config.name": "pipewire.conf"}}
            kept.append(o)
        elif t == "Node":
            p = o["info"]["props"]
            if not KEEP_CLASS.match(p.get("media.class", "")) or p.get("node.name") in DROP_NODE_NAMES:
                continue
            kept.append(trim_node(o))
            ids.add(o["id"])
        elif t == "Device":
            if o["info"]["props"].get("device.name", "").startswith(("alsa_card.usb-R__DE", "bluez_card", "alsa_card.pci-0000_36_00.6")):
                kept.append(trim_device(o))
        elif t == "Metadata" and o["props"].get("metadata.name") == "default":
            kept.append(o)
    seen = set()
    for o in live:
        if o["type"].endswith("Link"):
            i = o["info"]
            key = (i["output-node-id"], i["input-node-id"])
            if i["output-node-id"] in ids and i["input-node-id"] in ids and key not in seen:
                seen.add(key)
                kept.append({"id": o["id"], "type": o["type"], "info": {
                    "output-node-id": key[0], "input-node-id": key[1], "state": i["state"]}})
    return kept


def stream(node_id, name, binary, cls, media, props=None, state="running"):
    p = {
        "media.class": cls, "node.name": name, "object.serial": node_id + 1000, "media.name": media,
        "application.name": name, "application.process.binary": binary, "application.process.id": node_id,
        "application.process.host": "testhost", "application.process.user": "testuser",
        "node.autoconnect": True, "stream.is-live": True,
    }
    p.update(props or {})
    vol = {"volume": 1.0, "mute": False, "channelVolumes": [1.0, 1.0]}
    return {"id": node_id, "type": "PipeWire:Interface:Node", "info": {
        "state": state, "props": p, "params": {"Props": [vol]}}}


def link(link_id, out, inp, state="active"):
    return {"id": link_id, "type": "PipeWire:Interface:Link", "info": {
        "output-node-id": out, "input-node-id": inp, "state": state}}


def find(objs, name):
    for o in objs:
        if o["type"].endswith("Node") and o["info"]["props"].get("node.name") == name:
            return o
    raise KeyError(name)


def synthetic(objs):
    chat = find(objs, SINK + "Line14__sink")["id"]
    music = find(objs, SINK + "Line11__sink")["id"]
    system = find(objs, SINK + "Speaker__sink")["id"]
    pads = find(objs, "Pads")["id"]
    micros = find(objs, "MicrosPads")["id"]
    extra = []
    discord_out = stream(600, "Discord", "Discord", "Stream/Output/Audio", "Voice call",
                         {"client.api": "pipewire-pulse", "application.icon-name": "discord"})
    discord_in = stream(601, "Discord", "Discord", "Stream/Input/Audio", "Voice call",
                        {"client.api": "pipewire-pulse", "application.icon-name": "discord"})
    spotify = stream(602, "spotify", "spotify", "Stream/Output/Audio", "Some track", {"application.icon-name": "spotify-client"})
    chrome = stream(603, "Google Chrome", "chrome (deleted)", "Stream/Output/Audio", "Music player",
                    {"client.api": "pipewire-pulse", "application.icon-name": "google-chrome"})
    game = stream(604, "Game", "wine64-preloader", "Stream/Output/Audio", "Game audio",
                  {"application.icon-name": "applications-games"})
    pinned = stream(605, "Pinned Recorder", "pinned-recorder", "Stream/Output/Audio", "Playback",
                    {"node.dont-move": True, "target.object": SINK + "Speaker__sink"})
    internal = stream(606, "loopback-internal", "", "Stream/Output/Audio", "internal", {"node.link-group": "loopback-1"})
    internal["info"]["props"].pop("application.name")
    internal["info"]["props"].pop("application.process.binary")
    extra += [discord_out, discord_in, spotify, chrome, game, pinned, internal]
    extra += [
        link(900, 600, chat), link(901, micros, 601), link(902, 602, system),
        link(903, 603, music), link(904, 604, system), link(905, 605, system),
    ]
    # Hand-made combined source: faders 1 to 3, filtered, plus the pads.
    mic_lines = ["Line12", "Line10", "Line8"]
    nid = 700
    group = "combine-source-9001"
    micros_src = {"id": nid, "type": "PipeWire:Interface:Node", "info": {"state": "running", "props": {
        "media.class": "Audio/Source", "node.name": "Micros", "node.description": "Microphones",
        "node.virtual": True, "node.link-group": group, "object.serial": nid + 1000}, "params": {}}}
    extra.append(micros_src)
    for i, line in enumerate(mic_lines):
        sid = nid + 1 + i
        extra.append({"id": sid, "type": "PipeWire:Interface:Node", "info": {"state": "running", "props": {
            "media.class": "Stream/Input/Audio", "node.name": f"input.Micros_{line}", "node.virtual": True,
            "node.link-group": group, "object.serial": sid + 1000}, "params": {}}})
        extra.append(link(910 + i, find(objs, CONSOLE + line + "__source")["id"], sid))
    extra.append(link(920, nid, find(objs, "capture.micros_df")["id"]))
    return extra


def main(live_path, out):
    live = json.loads(scrub(open(live_path, encoding="utf-8").read()))
    objs = base(live)
    objs += synthetic(objs)
    write(out + "/dynamic.json", objs)

    basic = copy.deepcopy(objs)
    drop = ("Line13", "Line11", "Line9", "Line7", "Line12", "Line10", "Line8", "Line6", "Line5", "Line4", "Line3", "Line2", "Line1__")
    gone = set()
    for o in basic:
        if o["type"].endswith("Node"):
            n = o["info"]["props"].get("node.name", "")
            if (n.startswith(("alsa_output.usb-R__DE", "alsa_input.usb-R__DE"))
                    and any(f"HiFi__{d}" in n for d in drop)) or n.startswith(("Monitor-", "input.loopback", "input.Jeu", "input.Pads", "input.Micros", "Jeu", "Pads", "Micros")):
                gone.add(o["id"])
        if o["type"].endswith("Device") and o["info"]["props"].get("device.vendor.id") == "0x19f7":
            o["info"]["props"]["device.product.id"] = "0x0037"
            o["info"]["props"]["alsa.components"] = "USB19f7:0037"
    basic = [o for o in basic if o["id"] not in gone and not (
        o["type"].endswith("Link") and (o["info"]["output-node-id"] in gone or o["info"]["input-node-id"] in gone))]
    for o in basic:
        if o["type"].endswith("Node"):
            p = o["info"]["props"]
            if p.get("alsa.components"):
                p["alsa.components"] = "USB19f7:0037"
    write(out + "/basic.json", basic)

    appears = [stream(620, "Late Player", "late-player", "Stream/Output/Audio", "Song", {"application.icon-name": "multimedia-audio-player"}),
               link(930, 620, find(objs, SINK + "Speaker__sink")["id"])]
    write(out + "/update-appears.json", appears)

    moved = copy.deepcopy(appears)
    moved[0]["info"]["props"]["target.object"] = SINK + "Line11__sink"
    moved[1] = link(931, 620, find(objs, SINK + "Line11__sink")["id"])
    write(out + "/update-moved.json", moved + [{"id": 930, "type": "PipeWire:Interface:Link", "info": None}])

    write(out + "/update-disappears.json", [
        {"id": 930, "type": "PipeWire:Interface:Link", "info": None},
        {"id": 931, "type": "PipeWire:Interface:Link", "info": None},
        {"id": 620, "type": "PipeWire:Interface:Node", "info": None}])

    restarted = [o for o in copy.deepcopy(objs) if not (o["type"].endswith("Node") and o["id"] >= 600 and o["id"] < 700)]
    restarted = [o for o in restarted if not (o["type"].endswith("Link") and 900 <= o["id"] < 910)]
    for o in restarted:
        if o["type"].endswith("Core"):
            o["info"]["cookie"] += 1
    write(out + "/restart.json", restarted)


def write(path, objs):
    with open(path, "w", encoding="utf-8") as f:
        f.write("[\n" + ",\n".join(json.dumps(o, ensure_ascii=False) for o in objs) + "\n]\n")


if __name__ == "__main__":
    REPLACEMENTS.extend(load_replacements(sys.argv[3]))
    main(sys.argv[1], sys.argv[2])
