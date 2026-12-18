# Epic 50: Local network, listen and intercom

Share the console's sound on the local network: an HTTP stream, an RTP stream announced by SAP, and the VBAN intercom both
ways. Code: `app/src/lan/` (`bus.rs` the shared capture, `http.rs`, `rtp.rs`, `vban.rs`, `vban_send.rs`,
`vban_receive.rs`, `jitter.rs`, `ffmpeg.rs`, `access.rs`, `outputs.rs`, `rows.rs`), the section at the end of Settings, Remote
control (`crates/ui/ui/pages/settings/openstentor.slint`, `app/src/pages/app_settings.rs`) and the "Listen to the mix" button
of `app/src/api/remote_page.html`. Reference: `docs/local-network.md`. Nothing below has been run yet: the application was
written without compiling it on the development computer. Facts that were not checked against another program are marked
**check**.

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E50-01 | static | `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings` | no finding in `app/src/lan/`, `app/src/pages/app_settings.rs`, `app/src/api/remote.rs`, `ws.rs`, `service.rs` | to run |
| E50-02 | unit | `cargo test -p openstentor lan::vban` | header layout byte by byte, round trip of every format, a packet written by another program is read, each refusal has its reason, the rate index table, names cut to 16 bytes, PCM packing and unpacking, at most 1436 bytes, frame counter and its wrap | to run |
| E50-03 | unit | `cargo test -p openstentor lan::jitter` | nothing plays before the target, a gap becomes silence, late and repeated packets are dropped, a restarted stream is followed, counters wrap, running dry waits again, too much is trimmed | to run |
| E50-04 | unit | `cargo test -p openstentor lan::bus` | the capture opens for the first reader and closes for the last, the channels wanted come out in order, a mono track, names of channel sets | to run |
| E50-05 | unit | `cargo test -p openstentor lan::ffmpeg` | arguments of each codec, bit rate kept in its range, variable bit rate, Opus at 48 kHz, many channels in and cut to what the codec holds, encoders read from the listing | to run |
| E50-06 | unit | `cargo test -p openstentor lan::access` | ranges, the local network is told from the internet, the allow-list, the private key, user name and password, who can listen in words, secrets file without the password and with mode 0600 | to run |
| E50-07 | unit | `cargo test -p openstentor lan::http` | routes, host checks, 401 and 403 without detail, playlists, the page escapes the name, the WAV header, the encode runs only while someone listens and the limit holds, listeners stay when the codec stays, the server answers the page, the stream (headers) and 503 past the limit | to run |
| E50-08 | unit | `cargo test -p openstentor lan::rtp` | RTP header and big-endian samples, many channels give shorter packets, the SDP, the SAP packet and its deletion, only a group is announced | to run |
| E50-09 | unit | `cargo test -p openstentor lan::vban_send lan::vban_receive lan::playback lan::announce` | the destination must be typed and local, a stream arrives as VBAN packets on 127.0.0.1, only the allowed address and the chosen name are played, any packet becomes two channels, the player is pinned to its node, arguments of each announcing program | to run |
| E50-10 | unit | `cargo test -p openstentor lan::outputs lan::rows lan::tests` | the three qualities, who may listen follows the settings, Simple has the switch and nothing technical, Advanced has every output, every value is checked with a message, the key is made once and renewed on request, the password never shows, everything off by default and nothing listens | to run |
| E50-11 | unit | `cargo test -p openstentor prefs` | the defaults hold the sharing off | to run |
| E50-12 | unit | `cargo test -p openstentor api::remote` | the page strings still carry every text | to run |
| E50-13 | static | `just translations-check` | no text of the sharing missing or wrong in the eight catalogues | to run |
| E50-14 | e2e | Settings, Remote control, Simple mode, turn the switch on with a console connected | an address `http://<computer>:9174/listen` to copy, "0 listening", "Who can listen: Anyone on your network", a quality of three choices; no technical setting is shown | to run |
| E50-15 | hardware | Open the address in VLC, a browser (the page at `/`), and as an OBS Media Source (Local File off); then `mpv` and `ffplay` | the main mix plays in each, after about one second; the number of listeners follows | to run |
| E50-16 | hardware | Quality High, then Lossless; in Advanced MP3 at 192 with variable bit rate, Opus at 96, AAC, WAV | each plays; changing the bit rate keeps VLC playing; changing the codec makes VLC stop and need to be started again (**check**: the arguments of ffmpeg of each codec) | to run |
| E50-17 | hardware | Open 17 listeners at once with the limit at 16 | the 17th gets "503" and the encode is not started twice | to run |
| E50-18 | hardware | Turn on the private link, open the address without `?key=`, then with it, then renew it | 403 without, plays with, the old address fails; the phone remote has no Listen button while the link is private | to run |
| E50-19 | hardware | In Advanced give a user name and a password, then an allow-list that excludes this phone | the player asks for them (and takes `http://user:pass@host/…`); a wrong one gets 401; an address outside the list gets 403 | to run |
| E50-20 | hardware | With `avahi-publish-service` installed, turn the stream on, then off; then uninstall it | the stream is listed as "OpenStentor on <host>" then disappears; without it the page says that it is not announced | to run |
| E50-21 | hardware | Uninstall ffmpeg, turn the stream on | the page says how to install it; WAV still plays | to run |
| E50-22 | hardware | With the phone remote on, open it on a phone | a "Listen to the mix" button opens the page of the stream on port 9174 | to run |
| E50-23 | hardware | Advanced, turn the low-latency stream on, open VLC, Network streams (SAP) on this or another computer | the stream is listed by its name and plays with about 100 ms of delay (**check**: the SAP header and the SDP are read by VLC) | to run |
| E50-24 | hardware | The same, then give "One computer only" | nothing is announced; only that computer receives; the page says who can listen | to run |
| E50-25 | hardware | `pw-link`-free check on another Linux computer: `pw-cat` or the PipeWire RTP module on the group and port | the stream is received (**check**) | to run |
| E50-26 | hardware | Send the VBAN intercom to a computer running Voicemeeter or a VBAN receiver, name `OpenStentor` | the mix arrives, with about 20 ms of delay; the name and the format are right (**check**: byte 4, byte 7 and the counter) | to run |
| E50-27 | hardware | Receive from VBAN Talkie or Voicemeeter on a phone or PC at the allowed address, into Chat; then from another address; then another name | the voice comes out on the Chat channel and its fader moves the level; the level is shown; the other address and the other name are not played; **care**: no other stream, no default output changes | to run |
| E50-28 | hardware | Receive, then stop the sender; unplug the network | the playback closes within a second and starts again by itself; no click louder than the stream; the jitter buffer holds with a Wi-Fi sender | to run |
| E50-29 | hardware | Choose "Main mix and faders 1 to 8" for the HTTP stream with FLAC, then the VBAN send | the channels arrive separately (8 for Opus and FLAC, up to 256 for VBAN and WAV); a mix that is not on the same capture is refused with a message | to run |
| E50-30 | hardware | Turn everything on, then off | no process (`ffmpeg`, `pw-record`, `pw-cat`, `avahi-publish-service`) remains; nothing is written to the console (its settings are unchanged) | to run |
| E50-31 | hardware | Windows and macOS | the settings and the page work; the capture and the intercom playback say that they are not available on this system yet | to run |
