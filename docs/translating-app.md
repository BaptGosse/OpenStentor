# Translating the OpenStentor application

For a translator, human or not. The website has its own guide (`docs/translating.md` on the site branch).
English is the source. You fill one file for your language and touch nothing else.

| Code | Language | File |
|------|----------|------|
| `fr` `de` `nl` `it` `es` `zh` `ru` `da` | French, German, Dutch, Italian, Spanish, Simplified Chinese, Russian, Danish | `translations/<code>/LC_MESSAGES/openstentor-ui.po` |

`translations/openstentor-ui.pot` is the template and `qps` the pseudo-language of the checks: never edit them.
The files are standard gettext: Poedit, Weblate or any text editor opens them.

## How to work

Each entry is a text of the application. Write your text after `msgstr`; keep it empty when you cannot do it
yet, the application then shows English. A few things help:

- `#: path` says where the text is used. `msgctxt "…"` tells apart two uses of the same English words.
- `msgid_plural` comes with `msgstr[0]`, `msgstr[1]`…: write one form per line, as many as your language has
  (Russian three, Chinese one). The count is `{n}`.
- `#, fuzzy` means a human must read it again: the application ignores it until the flag is removed.
- `just translations` finds the new texts and updates every file without losing what is done.
  `just translations-check` lists what is missing and what is wrong; it fails on a broken placeholder.

## What must stay as it is

- **Placeholders** `{name}`, `{n}`, `{}`, `{0}`: copy each one, in any order, never translate the name inside.
  `{{` and `}}` are a single brace. A text with a placeholder missing or added is refused by the check.
- Line breaks `\n`, and the quotation marks around `{name}` when the English has them.
- Names that are never translated: **OpenStentor**, **RØDECaster Pro II**, **RØDECaster Duo**, **RØDE**, the
  names printed on the console (see below), commands and options between backticks, file names, `PipeWire`,
  `USB`, `MIDI`, `OSC`, `WebSocket`, `dB`, `kHz`, `V`.
- Units written beside a number may be adapted (`min`, `s`, `h`); the number is made by the program, with the
  decimal mark of your language.
- Short: buttons and labels are measured for English. German, Dutch and Russian texts run 30 to 40 % longer,
  so prefer the shorter word. Start the application with `--language qps` to see what does not fit.

## Tone

Plain and precise, as the application speaks to a person who records voices, not to an engineer. Say what
happens; no marketing words. Use the form of address sound people use with each other and keep it
everywhere. Typography of your language: French non-breaking space before `:` `?` `!`, real apostrophes `’`,
quotation marks of your language, no long dash. Capital letter at the start of a sentence, none on a label
that continues one (`{n} files`).

## Glossary of the labels of the console

The words of the console and of its manual. For the common words of sound (fader, gain, mute, pad…), take the
choice already made for the website in `site/src/lib/lang/<code>/glossary.md`.

| English | Rule |
|---------|------|
| System, Chat, Game, Music, Virtual A, Virtual B | printed on the console: keep |
| Main mix, Mix-minus | keep the console word; the sentence around them is yours |
| Fader, Virtual fader | as the glossary of your language; the console numbers them (`Fader 3`), keep the number |
| Channel | the strip of a fader; one word everywhere |
| Input 1, Combo input, USB 1, USB 2, Bluetooth, CallMe, Wireless | names of connectors and features: keep |
| Headphones 1 to 4, Speakers (Monitor) | names of outputs: translate `Headphones`, keep the number |
| SMART pads, Sound pads, Bank | `pad` and `bank` as in the glossary; `SMART` stays |
| Show | the console saves a “show”: use the word of the console in your language, one word everywhere |
| Record, Marker, Pause, Stop | the keys of the recorder, as printed on the console |
| Mute, Listen (Cue) | the keys of a channel |
| Phantom power (48 V) | `48 V` stays; the word as in the glossary |
| Gain, Level, Pan | as the glossary |
| APHEX, Aural Exciter, Big Bottom, Compellor | trademarks: keep |
| Noise gate, De-esser, Compressor, EQ, High-pass filter | the words of audio engineers of your language |
| Voice processing | what the console calls “processing” of a channel |
| Transfer mode, Freeze protection | OpenStentor’s own words; translate with care and keep them the same in every text |
| Firmware | as the glossary |

When a label is not in this table, translate it. When two texts disagree on a word, the first one wins:
change the second.
