# Credits

OpenStentor stands on work that other people chose to share. Thank you to each of them. None of these projects is
affiliated with OpenStentor or answers for it.

This page thanks free projects. It is not the list of every source.

## Knowing the console

| Project | By | Licence | What OpenStentor owes to it |
|---------|----|---------|------------------------------|
| [AccessCaster](https://github.com/ShaunPreece/AccessCaster) | Shaun Preece | GPL-3.0 | The measurements of the fader curve, point by point, which give the decibels shown beside the faders. Also the gain that comes with each microphone, and how pads, storage and updates behave. AccessCaster opens the console to people who use a screen reader |
| [rodecaster-protocol](https://github.com/Yeradon/rodecaster-protocol) | Yeradon | MIT | The framing of the USB messages: `crates/protocol/src/usb.rs` follows it ([licence](packaging/licences/rodecaster-protocol.txt)). Also the order of the outputs |
| [rodecaster-mcp](https://github.com/scottdsauer/rodecaster-mcp) | Scott Sauer | MIT | Values read on the screen of a Duo beside the stored ones, which confirm the units of the voice processing, and the states of the recorder |
| [LinCaster](https://github.com/GrantAbell/LinCaster) | GrantAbell and contributors | MIT or Apache-2.0 | Recorded exchanges about pads, their effects and the transfer modes |
| [companion-module-rode-rodecaster2](https://github.com/gcdkgrnvle/companion-module-rode-rodecaster2) | gcdkgrnvle, for Bitfocus Companion | MIT | The sequence that sets the level of a physical channel and gives it back to its fader |
| [rcp2-cli](https://github.com/x1h0/rcp2-cli) | x1h0 | MIT | The time zones, the languages, a USB id of the Duo, and the warning about the freeze with the kernel setting that stops it |
| [CasterManager](https://github.com/ernestoacostame/CasterManager) | ernestoacostame and contributors | MIT | The USB interface of the Streamer X, and a second look at the transfer of recordings |
| [alsa-ucm-conf](https://github.com/alsa-project/alsa-ucm-conf) | the ALSA project | BSD-3-Clause | The sound channels of the Pro II and the Duo in each USB mode |

The messages of the console are in formats of [JUCE](https://juce.com), the framework for audio software.

## Knowing the GoXLR

| Project | By | Licence | What OpenStentor owes to it |
|---------|----|---------|------------------------------|
| [GoXLR Utility](https://github.com/GoXLR-on-Linux/goxlr-utility) | Nathan Adams, Craig McLure, Lars Mühlbauer and contributors | MIT | It drives the GoXLR and OpenStentor talks to it. Its sources are the reference for the messages, the names and the accepted values |

## Making the application

- [Slint](https://slint.dev) draws the interface. It is used under the Slint Royalty-free Desktop, Mobile, and Web
  Applications License.
- [Radio Canada](https://github.com/cbcrc/radiocanadafonts), the typeface of CBC/Radio-Canada, under the SIL Open Font
  License 1.1.
- [Rust](https://www.rust-lang.org) and the crates linked into the programs. Each one is named, with its licence, in
  `THIRD-PARTY-NOTICES.txt`, which comes with every package.
- [RNNoise](https://gitlab.xiph.org/xiph/rnnoise) by Jean-Marc Valin and the Xiph.Org Foundation, in its Rust version
  [nnnoiseless](https://github.com/jneem/nnnoiseless) by Joe Neeman, under the BSD-3-Clause licence: the noise reduction
  of the virtual channels.
- [PipeWire](https://pipewire.org), [FFmpeg](https://ffmpeg.org) and [UDisks](https://github.com/storaged-project/udisks),
  which OpenStentor calls on Linux for sound, conversion and cards.

## Making the website

[Svelte and SvelteKit](https://svelte.dev) and [three.js](https://threejs.org), under the MIT licence.

Your work is used here and your name is missing, or something about it is wrong? Write to contact@baptgosse.eu: it will
be corrected.
