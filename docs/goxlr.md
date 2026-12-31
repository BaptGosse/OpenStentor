# GoXLR support (alpha)

OpenStentor does not drive the GoXLR or the GoXLR Mini itself. It talks to
[GoXLR Utility](https://github.com/GoXLR-on-Linux/goxlr-utility), which must be installed and running.

Nobody working on OpenStentor owns a GoXLR. This support has only run against the fake daemon described
below, never against a real device.

## In the application

A GoXLR item appears in the side panel, above Computer, when GoXLR Utility reports a GoXLR. On Linux it also
appears when a GoXLR is plugged in and the daemon does not answer, with what to do. Without a RØDE console, the
application opens on that page and hides the items that need one.

| Tab | What it does |
|-----|--------------|
| Console | the drawing of the GoXLR or the Mini: faders, mute and cough keys, presets, effect keys, encoders, sampler keys |
| Channels | the volume of the eleven channels in percent, the channel of each fader, what each mute key and the cough key cut |
| Routing | which input goes to which output, what the headphones play, the two mixes of each channel (advanced) |
| Microphone | type, gain, noise gate, compressor, equaliser, de-esser, bleep level |
| Effects | preset, megaphone, robot, hard tune and the four amounts (GoXLR only) |
| Sampler | bank and the four keys, play next and stop (GoXLR only) |
| Profiles | load and save the profile and the microphone profile |

The bleep and clear keys can only be pressed on the device: the daemon has no command for them.

In Settings, GoXLR: the switch that lets OpenStentor talk to GoXLR Utility (on by default), the name shown in
the side panel, and in the advanced interface the address of the daemon.

`openstentor --demo-goxlr full`, `mini` or `both` runs the fake daemon inside the application, with or without
`--demo`.

## Connection

The `openstentor-goxlr` crate (`crates/goxlr`) connects to `ws://127.0.0.1:14564/api/websocket`, the web
server of GoXLR Utility. 14564 is its default port; if you changed it in GoXLR Utility, give OpenStentor the
same one.

## What the crate does

- Reads the status of each mixer: faders and their mute buttons, channel volumes, routing, submixes, monitor
  output, cough button, microphone processing, effects and sampler (GoXLR only), a few settings, and the
  names of the profiles, presets and samples.
- Follows the changes the daemon sends.
- Sends commands for those same things, loads and saves profiles, and reads the level of the microphone.

Lighting, sample editing, the detailed settings of the effects and the settings of the daemon itself are not
covered: use the interface of GoXLR Utility for them.

## Without a GoXLR

The crate has a fake daemon that speaks the same protocol from two invented statuses
(`crates/goxlr/fixtures`), one GoXLR and one GoXLR Mini. The tests use it, and so can a demo mode. It copies
the checks of the daemon for the commands above, not all of its behaviour.

## How the format is checked

`tools/goxlr-check` is built against the crates of GoXLR Utility 1.2.4. It reads our statuses and commands
with the daemon's own types, writes them again and compares, compares every list of names, and applies
patches both ways with the library the daemon uses. The `goxlr` job of the tests runs it:

```sh
cargo run --manifest-path tools/goxlr-check/Cargo.toml
```

A match shows that the messages have the right shape, not that the device behaves as expected.
