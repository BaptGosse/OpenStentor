# Local network: listen and intercom

Broadcast, Local network tab (the phone remote and the API stay in Settings, Remote control). Everything is **off by default**, listens on the local network only
when turned on, never sends anything to the internet, and writes nothing to the console. The code is in `app/src/lan/`.

One capture of the console (`bus.rs`; `pw-record` on the capture node the meters use, or the shared `cpal` stream on Windows and macOS) feeds every output that runs; it is
open only while an output reads it. The outputs are one module each (`http.rs`, `rtp.rs`, `rtsp.rs`, `ndi.rs`,
`vban_send.rs`, `vban_receive.rs`) and one small entry in `outputs.rs`; the page is drawn from the rows of `rows.rs`, so a new output
(AirPlay, say) adds a module, an entry and its rows without touching the others. The channels sent are a
*channel set* (`bus::ChannelSet`): the main mix, or a list of what the capture exposes (`main,fader-1,fader-2`).

| | Good for | Delay | Needs |
|-|----------|-------|-------|
| HTTP stream | anything: browser, VLC, mpv, OBS Media Source, Kodi, a phone, a television | about 1 s | ffmpeg, except for WAV |
| RTP announced by SAP | VLC (Network streams, SAP), PipeWire on another computer | about 100 ms | nothing |
| RTSP stream | VLC, ffplay, the OBS Media Source: an address to open, uncompressed, several players | about 100 ms | nothing |
| NDI audio | NDI software on the network (OBS with the NDI plugin, vMix, NDI Studio Monitor) | about 100 ms | GStreamer, its NDI plugin and the NDI runtime |
| VBAN intercom | talking: Voicemeeter, VBAN phone apps, another OpenStentor | about 20 ms | nothing; to play into the console, `pw-cat` |

## Listen (HTTP)

Each way of listening is one line, from the most common need to the most specialised: its switch, what turning it on does and
for whom, what it is doing now ("On, 3 listening", "Problem: ..."), its address and the key that copies it. "Settings" opens its
settings in place, one output at a time; Advanced adds every value there. The lines are the same in both modes.

Simple mode, in the settings: a quality (Normal is MP3 at 128 kbit/s, High is MP3 at 320 kbit/s, Lossless is FLAC), the mix that is sent, who can listen, and a *private link* (a random key in the address, `?key=…`).
`http://<computer>:9174/listen` is the stream (`audio/mpeg`, `icy-name`, `icy-br`), `/listen.m3u` and `/listen.pls` are
playlists, `/` is a page with an `<audio>` element and a line for VLC, a browser and OBS. In OBS: Media Source, turn off
Local File, paste the address. The phone remote page shows a "Listen to the mix" button when the stream is on and has no
key, password or allow-list.

Advanced mode: codec (MP3, Opus, AAC, FLAC in Ogg, WAV), bit rate within the range of the codec (MP3 and AAC 32 to 320, Opus
6 to 510), variable bit rate, sample rate (48 or 44.1 kHz; Opus 48 only), channels (MP3 and AAC stereo at most, Opus and
FLAC 8, WAV any number), what is sent, port, path, most listeners (16 by default), name and description (`icy-name`,
`icy-description`), the name announced on the network, a user name and password (HTTP Basic), and an allow-list of
addresses or ranges. A change keeps the listeners when the codec stays the same (the encode restarts); when the codec
changes they are let go and their player starts again. WAV is made without ffmpeg. When ffmpeg is missing the page says how
to get it (`winget install ffmpeg`, `brew install ffmpeg`, the package of the distribution).

The stream is announced with DNS-SD (`avahi-publish-service`, or `dns-sd` on macOS and Windows with Bonjour) when one of
them is installed, as `_http._tcp` with `path=/listen`; it ends with the feature. It is not announced when the private
link is on, since the key would show.

Who can listen is said on the page: "Anyone on your network", "Only with the private link", "Only these addresses", "Only
with the user name and the password". The checks come before any route and answer 401 or 403 without saying which one
failed; secrets are compared in constant time; the key is never logged. The key, the user name and the hash of the password
are in `lan-secrets` in the configuration folder (mode 0600), not in `preferences.json`.

- **Who is answered at all.** With an allow-list, only the addresses in it. Without one ("Anyone on your network"), only the
  local network: private, loopback and link-local addresses, IPv6 unique-local and link-local, and the 100.64.0.0/10 block
  that Tailscale and similar overlays use. An address of the internet is not answered, even though the port listens on
  every interface (a port forwarded on the router does not make the stream public). To allow one, put it in the list.
  The HTTP and RTSP servers drop such a connection before reading anything.
- **Taking access away is immediate.** Changing the allow-list, the private link or the login cuts the listeners and the
  RTSP sessions that are connected: they must come back and be checked again.
- **Guessing.** The failed tries (a wrong password, a wrong key, an address refused) are counted for each address, by
  HTTP and RTSP together. After three, the address is not answered at all for 0.25 s, then 0.5 s, 1 s, and so on up to 5 s;
  a good request or ten minutes without failure forgive them. Asking without credentials, the first step of every
  player, is not a failure. RTSP also closes the connection after a refusal for the allow-list and after three refusals
  with 401.
- **The password** is kept as a salted hash (`v2:<rounds>:<salt>:<hash>`, a random 16-byte salt, 100,000 rounds of SHA-256).
  A file of an older version holds an unsalted hash: it is ignored, so the login asks for the password again. The user name
  cannot contain a colon (it separates it from the password in a Basic header).
- **HTTP/1.0 and HEAD.** Players that speak HTTP/1.0 (some televisions, `ffplay`, old VLC) get the stream; without a `Host`
  header they get the stream route only (the page and the playlists need the host to write their addresses). `HEAD`
  answers the headers alone and starts no encode.

Tried on 19 December 2026 on the whole application (0.7.0 build, Linux, demo), asked from several addresses of the same computer
with requests that open no sound: without the key of the private link, or with a wrong one, the stream, the page and the playlist
are refused (403); without the right name and password HTTP and RTSP are refused (401), six wrong tries in a row are slowed down
and another address is not held back by them; an address outside the list gets no answer; a request made under the name of a web
site is refused even from an address of the list. Three players at once, over HTTP, RTSP over TCP and RTSP over UDP, got the stream.
With "Most listeners" at 2, over HTTP then RTSP: a third player is refused (503), the two others keep the sound, the number of
listeners follows within 0.1 s, and the place of the one that leaves is given to the next.

The first time the port is opened, Windows asks whether to allow the application through its firewall: allow private
networks only.

## Low-latency stream (RTP and SAP), Advanced

RTP packets of 16-bit linear audio (L16, payload type 96, 48 kHz) to a multicast group (239.255.74.1:5004 by default),
announced every 5 seconds to 224.2.127.254:9875 (SAP, SDP in the payload; a deletion is sent when it stops). TTL 1 by
default, 16 at most. Channels: the set chosen, 8 at most for AES67-style receivers is advised, up to 64 are sent (the
names of the channels are in the `i=` line of the description). **A multicast stream cannot be protected**: the page says
so; "One computer only" sends to a single address instead, announces nothing, and is the private option.

**Opening it in VLC.** The stream is payload 96, which VLC cannot open from an `rtp://` address: it needs the
description (SDP). Three ways, shown in the RTP card in both modes while it runs: VLC's own list (Playlist, Local
network, Network streams (SAP)); "Save a file for VLC", which writes `OpenStentor.sdp` into the Downloads folder (the one
the desktop names on Linux) for Media, Open File; and, when the HTTP sharing is on, the line "Open in VLC", an address
`http://<ip>:<port>/rtp.sdp` (with the private key when there is one) to paste in Open Network Stream. The route answers
`application/sdp` with the description of the stream running, follows the same rules as the other HTTP routes (list of
addresses, private key, user name and password), and answers 404 while the RTP stream is off. Nothing new is started: with
the HTTP sharing off only the file is offered.

## RTSP stream, Advanced

`rtsp://<computer>:8554/mix`: the port (8554) and the path (`mix`) can be changed. Pure Rust (`rtsp.rs`, `std::net`), the same
on every system. VLC, ffplay and the Media Source of OBS (Local File off) open it; the page shows the address to copy.

- Methods: OPTIONS, DESCRIBE (SDP), SETUP, PLAY, TEARDOWN and GET_PARAMETER (the keepalive). Others get 405 or 501.
- Description: L16 (or L24, "Sample size") at 48 kHz with as many channels as the set chosen, payload type 96, `a=ptime`, the
  names of the channels in the `i=` line and in `a=x-channel-names:` (no standard attribute carries them: players ignore it),
  `a=control:track1` under `Content-Base: rtsp://<host>:<port>/<path>/`.
- Transports: RTP over UDP unicast to the client ports of the connection's own address (a `destination=` is ignored, so a
  client cannot send the sound to a third computer), and RTP interleaved in the RTSP connection (`$`, channel, length) for
  clients that ask for TCP (VLC with `--rtsp-tcp`, OBS and ffmpeg when UDP is blocked). Multicast and SRTP are refused with 461.
- One capture, one packetiser (`rtp::Packetizer`, 5 ms packets by default, cut to what fits in a datagram: the description tells the real duration), many clients (8 by default, 64 at most); the
  capture closes 20 s after the last client left. RTCP sender reports every 5 seconds, on the RTCP port or channel.
- Sessions: a client must show a sign of life within 60 seconds (`Session: <id>;timeout=60`, any request or, over TCP, any
  packet it sends); after 65 seconds the session is dropped. A session belongs to the address that made it. Closing the
  connection ends an interleaved session at once.
- Protection: every request, whatever the method, is checked with the allow-list ("Only these addresses") and, when "User name
  and password" is on, Basic authentication with the user name and the password of the HTTP stream (`lan-secrets`). A refusal is
  401 or 403 without detail. **Basic travels unencrypted**: the page says so. The private link (a key in the address) does not
  exist for RTSP.
- Reads have deadlines (10 s for a request, 15 s of silence on a connection without a session). Each client reading in the
  connection has its own queue (256 packets, about a second at 5 ms) and a thread that writes it: a client that stops
  reading is dropped when its queue is full and never holds back the others.
- The packet time announced (`a=ptime`) is the real one, in whole milliseconds: packets are cut to a whole number of
  milliseconds (336 frames, 7 ms, for stereo L16 under 1400 bytes), and the same is announced by SAP.

## NDI audio, Advanced

NDI's library is proprietary and is **never bundled**. The switch works when `gst-launch-1.0` and `gst-inspect-1.0` are found
and `gst-inspect-1.0 ndisink` succeeds, which needs the NDI plugin of gst-plugins-rs (`gst-plugin-ndi` in some distributions)
and, for it to load, the NDI runtime that the person installs from ndi.video (NDI Tools or the runtime package). When
something is missing the page says what to install and the switch stays off ("GStreamer is not installed", "The NDI plugin of
GStreamer is not available", "cannot send sound alone"); the three cases are told apart by `ndi::detect`.

The capture is written as 32-bit float samples to the standard input of one `gst-launch-1.0` child process: `fdsrc` with raw
`audio/x-raw,format=F32LE,layout=interleaved,rate=48000,channels=N` caps (channels beyond two without positions), then
`audioconvert ! queue ! ndisink ndi-name=<name>`. If the sink does not take audio alone but `ndisinkcombiner` exists, the sound
goes to the combiner with a 64x36 black live picture, as `ndisinkcombiner` wants a video stream to time against. The name of
the source is cleaned of quotes, backslashes and `!`; NDI shows it after the name of the computer ("COMPUTER (OpenStentor)").
Stopping closes the standard input so that GStreamer ends the stream, then kills the process after half a second. If the
process stops by itself the page says so with its last line of output. NDI cannot be protected by a password.

Written from the documentation of gst-plugins-rs, **not tried**: there is no NDI plugin on the computer it was written on
(`gst-inspect-1.0 ndisink` answers that there is no such element). The property is `ndi-name`; whether `ndisink` takes `audio/x-raw`
directly or only `application/x-ndi` from `ndisinkcombiner` depends on the version of the plugin, which `ndi::detect` reads from
the output of `gst-inspect-1.0 ndisink`.

NDI® is a registered trademark of Vizrt NDI AB.

## Intercom (VBAN), Advanced

Send: the set chosen (stereo mix by default), 48 kHz, PCM 16 or 24 bit, frames of 16 to 256 samples (cut to 1436 bytes a
packet), to the address typed (nothing is sent until one is typed, and an address on the internet is refused; the
broadcast address is allowed when typed), under a stream name of 1 to 16 characters.

Receive: the stream of the chosen name, from the allowed addresses only (by default the address typed as destination; a list
can be given), through a jitter buffer (20 ms by default, 5 to 500) into a playback channel of the console (Chat by default),
which has its own fader there. It is played by `pw-cat` pinned to that node (`node.dont-fallback`, `node.dont-move`,
`node.dont-reconnect`): it never changes a default or another stream. Only 48 kHz is played. The level is shown. The
playback closes by itself when nothing arrives for a second.

VBAN has no password: the allow-list and the stream name are the protection, and the address of a sender can be faked on
a local network (the row says so). Whatever a sender writes, each sample is held between -1 and 1 and a value that is not a
number is silence.

## Mixes on this computer

Broadcast, Mixes tab. OpenStentor can make mixes of its own from the console's multitrack
channels, to send exactly what each output needs and to leave channels out. This is **not** the Mixes page of the console:
nothing is written to the console, the mixes only exist on this computer. Code: `app/src/softmix/`.

A mix has a name, a mono or stereo output, an optional limiter at -1 dBFS and, for every channel of the console (named as
the application shows them: the given name of a fader, else its source), an "in the mix" switch, a level from off to +10 dB,
a mute and a pan. The desk draws each channel as a strip of the Mixes page, one fixed width each, scrolling sideways: its
key in the colour and with the number of the bar above the pages, lit while the channel is in the mix (pressing it takes the
channel out or puts it back), its name, its fader with a meter beside the slot, its reading and its mute key. The master
follows after a gap, with its fader and meter. Simple mode stops there. Advanced adds the pan under each key, the limiter
on the master, the effects of one channel (gain before the effects, low, middle and high in dB, high-pass filter,
compressor), and the whole mix in named lines: mono or stereo, delay, offer to other software, presets, comparison.

Where each output takes it: "What is sent" of the HTTP stream, the RTP stream and the VBAN intercom lists the console's sets
first, then the mixes ("Radio mix (mix on this computer)"), and radio streaming has its own choice (docs/streaming.md). A
mix is a source named `mix-<number>` (`bus::mix_source`); the number never changes when the mix is renamed. A mix cannot be
sent together with other channels.

Where it is computed: in Rust, on the capture that the outputs already share, by `softmix::source::MixSource`, which is
read by the bus of the mix. One bus, so one computation of the mix whatever the number of outputs and listeners reading it.
The capture holds **every** channel of the mix, in or out, so that switching a channel in or out, moving a level or muting
never changes what is captured: the outputs keep running and follow at the next block (about 10 ms). Only changing between
mono and stereo, or deleting the mix, ends the source and so restarts what sends it.

The maths (`softmix::dsp`), on 32-bit float frames at 48 kHz:

- level: decibels, `10^(dB/20)`, from -90 dB (shown as off, silence) to +10 dB;
- pan of a mono channel in a stereo mix: constant power, -3 dB on each side at the centre, `cos` and `sin` of a quarter
  turn; pan of a stereo channel: a balance, unity on both sides at the centre, the far side fading out;
- mono mix: the channels are added, a stereo channel counting for half of each side; the pan does not apply;
- a change of level, pan, mute or switch moves in a straight line over 240 frames (5 ms at most), so nothing clicks;
- limiter: the sum never goes over -1 dBFS; it reacts at once and lets go over about 40 ms. It is a peak limiter without
  look-ahead, so a very loud transient is shortened rather than rounded. Leave it on unless another stage limits;
- cost: about two million multiply-adds a second for a mix of nine stereo channels, nothing for a channel that is out or
  at the floor; four such mixes are timed by a unit test with a generous limit, not measured in a real run.

Offered to other software (Advanced, "Offer to other software"): on Linux a mix can also be a source for other programs,
named `RØDECaster: Radio mix`, with `pw-cat` (`softmix::offer`, the names and arguments in `channel_sources.rs`). It stops when it is
turned off, when the mix is deleted and when the application quits. The same mix is a virtual channel of the Computer page,
with effects on the whole of it and what Windows and macOS need ([virtual-channels.md](virtual-channels.md)).

### The mixing desk

The Mixes tab is a desk (`crates/ui/ui/pages/broadcast/desk.slint`, data in `softmix::desk`). At the top, the mix to work on
(choose, add, duplicate, delete, rename) and "Listen here". Under it the chips of the outputs that send the shown mix
(`softmix::chips`: "NDI", "Icecast: My radio", "HTTP stream (off)" when the output is set to it but not running). Then one
strip for each channel of the console, with the fader of the console's own cap, a mute, an "in the mix" key and a meter,
and the master strip at the right with the meter of the mix; the desk scrolls sideways when there are many channels. The
fader runs from off at the bottom to +10 dB at the top, with 0 dB at about six tenths of the way up. A change goes through
`Registry::edit`, so the outputs follow without restarting. The colour of a strip is a fixed colour for the kind of channel,
not the colour given on the console. Advanced adds the pan knob, the limiter, and under the desk: the effects of one chosen
channel, the delay and mono or stereo of the whole mix, presets, and the comparison of two mixes.

Effects (`softmix::effects`, run per channel before the fader, only when turned on): a trim of -24 to +24 dB; a high-pass
filter at 80 Hz (second order, Butterworth); a tone control of three bands, a low shelf at 120 Hz, a peak at 1 kHz and a
high shelf at 8 kHz, each -12 to +12 dB; a compressor, fixed at -18 dB threshold, 3:1, 10 ms attack, 120 ms release,
without make-up gain, linked on both sides of a stereo channel. The master fader of a mix is a gain before the limiter
(smoothed like the others) and the delay of a mix, 0 to 500 ms, holds the whole mix back after the limiter, for example
to line it up with a picture. The effects and the delay are timed by no test; their checks are in
`docs/tests/52-broadcast-page.md`. Changing the delay while sending makes a short gap.

"Listen here" plays the shown mix on the default output of the computer with `pw-cat` (Linux only for now); it follows the
mix being shown, and stops when the desk is left. The microphones are in the mix: wear headphones. "Compare with" keeps a
second mix to hold against the first: "Switch to the other mix" shows it and keeps the first as the other one, so that the
two can be heard in turn. Presets are mixes kept without a number in `software-mix-presets.json` next to the mixes; loading one
puts its levels, pan, effects, master, delay and limiter into the shown mix, channel by channel, keeping its name.

Every output that can send a mix has a "Mix" choice (the console's main mix, or a mix of this computer) and "Make a mix for
this", which makes a mix with every channel at 0 dB named after the output ("NDI", "NDI 2") and sends it there. Both are
in the settings of each output, in Simple mode too. The top of the page says what is on air, with the mix each output sends and
a key that stops it.

Storage: `software-mixes.json` in the settings folder of each console, next to the layouts and the mix profiles. A file that
cannot be read is left alone and nothing is written over it. The mixes shown are those of the console in the window.

## From a program

The switches of this page, and the mixes, can be driven by the automation interface (`lan.state`, `lan.share`, `lan.output`,
`mixes.list`, `mix.strip`, see [automation.md](automation.md)). `lan.state` says for each output whether it is on, whether it
runs and why not, where to listen and how many listen. Over the network it leaves out the address of a private HTTP link,
and turning on the intercom that plays into the console is refused there.

## Systems

The RTSP server is the same on every system; GStreamer and its NDI plugin exist on Windows and macOS too.

Everything works on every system. On Linux (and the BSDs with PipeWire) the capture is `pw-record` and the intercom plays
with `pw-cat`. On **Windows and macOS** the console's sound devices are read through `cpal` (WASAPI, Core Audio) by
`platform/audio.rs`: the device is found by its name (`meters::kind_from_name`), the multitrack input is taken when there is
one and the stereo one when that is all there is, and its channels follow the same layout as the meters. One stream is shared
by every reader (`capture_hub.rs`): opened for the first, closed for the last, whatever the readers are (the network outputs,
radio streaming, software mixes). The intercom plays into the output device of the console whose name carries the name of the
channel (`System`, `Chat`, `Game`, `Music`, `Virtual A`, `Virtual B`); when none does, the page lists the outputs the console
shows. The sound system does not convert the rate: a console device that runs at 44.1 kHz is read for radio streaming (the
encoder follows its rate), but the network outputs, the software mixes and the intercom say that they need 48 kHz. On macOS the
first read waits for the permission to use the microphone.

## What is not verified

Nothing here was compiled or run on a console. See `docs/tests/50-local-network.md` for what to check, and in particular the
points marked **check**: the RTSP fields (`Transport`, `RTP-Info`, the `a=control` lines) with VLC, ffplay and OBS, the NDI
pipeline with a real plugin, the VBAN fields below, the SAP header read by VLC, the ffmpeg arguments of each codec, the
level of the multichannel layout of the capture.

VBAN fields written from memory of the public specification: the sample rate index table (the order after 384 kHz),
the bit positions of the sub-protocol (bits 5 to 7 of byte 4), the codec (bits 4 to 7 of byte 7) and the format (bits 0 to
2 of byte 7), the maximum of 256 samples and 1436 bytes a packet, and the little-endian frame counter. The "reserved" bit
3 of byte 7 is ignored.

## VBAN checked against its specification

The header was compared on 18 December 2026 with VB-Audio's "VBAN Protocol" specification, revision 13 (September
2025): the 28-byte header, the sample rate index in bits 0 to 4 of `format_SR` and the sub-protocol in bits 5 to 7, the
data type in bits 0 to 2 of `format_bit`, bit 3 kept at zero and the codec in bits 4 to 7, the 21 sample rates in the
specification's order, 256 samples per frame at most, 1436 bytes of data per packet at most, port 6980, and little-endian
frame counter and samples. Interworking with Voicemeeter and the VBAN phone applications has not been tried yet.
