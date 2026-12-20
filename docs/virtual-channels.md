# Virtual channels

A virtual channel is one microphone made of several channels of the console. You choose what goes in, what happens to it
and where it comes out: your two microphones without the noise of the fan, with the pads added as they are, for Discord.
Nothing is written to the console, and the channels themselves do not change.

It is also a mix of Broadcast, Mixes: the same list, the same levels, the same file (`software-mixes.json` in the folder
of the console). A change made on one page shows on the other, and an output of Broadcast can send it.

## My microphones, cleaned, for Discord

1. Computer, Virtual channels, "My microphones, cleaned". The channels that carry a microphone go in, the low cut and the
   noise reduction are on, and on Linux the channel is offered to other programs.
2. Press the keys of the channels to take one out or to put one in.
3. In Discord: User Settings, Voice and Video, Input Device, "RØDECaster: My microphones, cleaned". When Discord already
   uses a microphone, it is listed under "Where it comes out": "Use here" gives it the channel.

From Channels, the key "Clean this microphone for calls…" under Voice opens the tab for that microphone alone.

The four ready-made starts are "My microphones, cleaned", "Microphones and pads", "Everything" (every channel, without any
effect) and "Empty".

## What goes in

The keys are the channels of the console, with their colour and number; a lit key goes in. A fader with no source on it is
not shown. Each channel that goes in has its level, from off to +10 dB, and, when an effect is on, a key:

- **Effects**: the channel goes through the effects;
- **As it is**: it is added after them. This is the usual place of the pads, the music and the calls, because noise
  reduction takes whatever is not a voice for noise.

What goes around the effects waits as long as they do, so the two stay in step.

## What happens to it

Eight effects, each once, in an order you change with "Earlier" and "Later". A lit key is on. The sound goes from top to
bottom, then through the master of the mix and its limiter at -1 dBFS.

| Effect | What it does | Simple | Advanced adds |
|---|---|---|---|
| Low cut | takes away the rumble | cuts under | steepness (12 or 24 dB per octave) |
| Noise reduction | takes away what is not a voice | strength | mute what is not a voice |
| Noise gate | closes the sound while nobody speaks | closes under | how far down, opening, hold and closing times |
| De-esser | softens the "s" and the "sh" | softens by up to | works above, starts at |
| Equaliser | fuller, clearer or brighter | low, middle, high | the three frequencies |
| Compressor | brings quiet and loud words closer | starts at, ratio, make-up gain | reaction and release times |
| Gain | louder or quieter | gain | |
| Limiter | never over a level | never over | release time |

Switching an effect on or off, moving it or changing a setting is faded, so nothing clicks. The reading beside a lit key
says what the effect takes away now.

**Delay.** The noise reduction holds the sound back by 20 ms: it works on blocks of 10 ms and needs the next one. The other
effects add nothing. The page says which it is. The way to the other program (PipeWire, its own buffers) comes on top and
was not measured.

**Noise reduction.** It is [RNNoise](https://gitlab.xiph.org/xiph/rnnoise) in its Rust version, `nnnoiseless`, so it is the
same on Linux, Windows and macOS and there is nothing to install. At 90 %, the usual strength, the noise can fall by 20 dB
at most; 100 % takes everything it finds away, and a voice may sound hollow.

## Where it comes out

**Microphone for other programs.** On Linux, a source called "RØDECaster: name of the channel" appears while the switch is on
and OpenStentor runs (`pw-cat`, node `openstentor.<console>.mix-<number>`). It does not depend on "Offer each channel to
other software".

Windows and macOS let only a driver add a microphone, and OpenStentor installs none. With a virtual cable installed
([VB-CABLE](https://vb-audio.com/Cable/) on Windows, [BlackHole](https://github.com/ExistentialAudio/BlackHole) on macOS),
OpenStentor plays the channel into it and says which microphone to choose in the other program. A cable carries one
channel. Without a cable the page shows no switch; the outputs of Broadcast still send the channel, and OBS can read them.

**Broadcast.** In Broadcast, choose the virtual channel as the mix of the radio or of an output of the local network.

**Listen here** (Linux) plays it on this computer. The microphones are in it: wear headphones.

## Other ways to make a microphone

| | Virtual channel | Combined source | Each channel |
|---|---|---|---|
| Made by | OpenStentor, while it runs | PipeWire, also while OpenStentor is closed | OpenStentor, while it runs |
| Holds | the channels you choose, with levels | microphones and pads | one channel each, as it is |
| Noise reduction | RNNoise | DeepFilterNet, stronger, when its plugin is installed | none |
| Other effects | seven | none | none |
| Appears | at once | after PipeWire restarts | at once |
| Systems | Linux; Windows and macOS with a virtual cable | Linux | Linux |

The two others are at the foot of the tab.

## From the command line and the API

```sh
openstentor virtual list
openstentor virtual create microphones --name Voices --offer
openstentor virtual channels Voices fader-1 fader-2
openstentor virtual effect Voices noise-reduction on strength=80 --place 1
openstentor virtual offer Voices off
```

The methods are `mixes.list`, `mix.create`, `mix.channels`, `mix.effect`, `mix.offer` and `mix.strip`
([automation.md](automation.md)). Deleting a virtual channel is done in the application only.

## What was checked

The effects were tested on made sounds: a hiss falls by more than 12 dB while a synthetic voice keeps its level within
3 dB, the delay is the one the page tells, an order counts, and switching, moving and setting an effect leaves no step in
the sound. The effects take no memory while sound is made. A real voice in a real call, Windows, macOS and the
virtual cables were not tried: see the hardware lines E12-143 to E12-149 of the
[test book](tests/12-computer-audio.md).
