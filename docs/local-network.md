# Local network: listen and intercom

Settings, Remote control, at the end of the page. Everything is **off by default**, listens on the local network only
when turned on, never sends anything to the internet, and writes nothing to the console. The code is in `app/src/lan/`.

One capture of the console (`bus.rs`, `pw-record` on the capture node the meters use) feeds every output that runs; it is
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

Simple mode: one switch, a quality (Normal is MP3 at 128 kbit/s, High is MP3 at 320 kbit/s, Lossless is FLAC), the address to
copy, the number of listeners, who can listen, and a *private link* (a random key in the address, `?key=…`).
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

The first time the port is opened, Windows asks whether to allow the application through its firewall: allow private
networks only.

## Low-latency stream (RTP and SAP), Advanced

RTP packets of 16-bit linear audio (L16, payload type 96, 48 kHz) to a multicast group (239.255.74.1:5004 by default),
announced every 5 seconds to 224.2.127.254:9875 (SAP, SDP in the payload; a deletion is sent when it stops). TTL 1 by
default, 16 at most. Channels: the set chosen, 8 at most for AES67-style receivers is advised, up to 64 are sent (the
names of the channels are in the `i=` line of the description). **A multicast stream cannot be protected**: the page says
so; "One computer only" sends to a single address instead, announces nothing, and is the private option.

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
- Reads have deadlines (10 s for a request, 15 s of silence on a connection without a session), writes 1 s: a client that
  cannot follow is dropped.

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

VBAN has no password: the allow-list and the stream name are the protection.

## Systems

The RTSP server is the same on every system; GStreamer and its NDI plugin exist on Windows and macOS too (the capture itself,
see below, does not yet).

Linux (and the BSDs with PipeWire): everything. **Windows and macOS**: the protocols, the HTTP server, the page, the
settings, the checks and WAV streaming are the same code, but the capture of the console's sound card is not written yet
(it needs a `cpal` input like the one the meters use, behind `bus::Provider`) and neither is the playback into the console
(a `cpal` output behind `playback::Player`); the page says so. Nothing in the encoders depends on the system.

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
