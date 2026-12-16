# Interface design

OpenStentor is used next to a mixing desk, often while something is being recorded. The interface
takes its materials and its habits from that desk, so that a person who knows the console already
knows the application.

## The idea

**One channel is one column.** Channels keep the same order, number and colour everywhere: on the
drawn console, in the meter bridge above every other page, in the mixes. Nobody has to look for
channel 3 twice.

**The page is the desk, not a stack of cards.** The background is the matte grey of a desk. What
holds a value is a darker well sunk into it, what can be pressed is a lighter key standing on it.
Sections are separated by space, a shared left edge and a printed line. A box is drawn only around
something that is really contained: the display, a dialog, a list that scrolls.

**No brand colour.** Lettering and caps are white, as on the console. Strong colour means one of
two things: a channel or pad (its own colour, also used for the controls that act on it), or a lamp.

**The Console page is the showpiece.** It draws the console from above, live and operable, so that
a person finds each control where their hand knows it: 1626 by 1443 units, with every part in the
proportions of the real console. The caps stand where the physical faders are. The display is our own
composition: it tells the state of the console without reproducing its screen. Everything else is
quiet, aligned and fast. What the hardware does not have is limited to the names of channels and
pads, the bank number, and readings in advanced mode.

The body carries no name and no logo; the firmware is read in Advanced, in the navigation. On the
display, the ground behind the time is red while recording and orange when paused. The Voice, fifty
bars in thirteen colours, is the live level of the main mix: it is born in the middle and travels to
both ends, flat in silence.

**The Duo has its own drawing, in the proportions of the real console.** The body is almost square,
1434 by 1498 units (the origin is the top left, as for the Pro II). Everything that is a part of the Pro II
comes back at 1.17 times its size: strips, caps, listen and mute keys, headphone knobs (1.16) and
encoder; the pads are 156 against 142, the fader travel is 332 units (388 px) and the strips stand
195 apart. Two headphone knobs with 1 and 2 under them and the headphones drawing between, the
encoder with its line to the display, four strips, six pads in two columns with their bracket and
two bank keys, two combo sockets, two white tabs and the red key behind the top edge. The display
keeps our own composition at 1.17, centred in the Duo's glass. What the real Duo does not have is not
drawn: no record key and no lamp on the body (recording starts from the display, so the recorder
zone of the glass is drawn as a key, with a menu and a tip, and F12 works on every model), and no
name, no logo and none of the partners' badges: the three zones where they stand stay empty. The
numbers are kept in
`console/duo.slint` (`DuoPlan` and `DuoChassis`).

### What was rejected

The first plan was what any dark audio application gets: near-black background, one violet accent,
rounded bordered cards, a neutral grotesque. It said nothing about a mixing desk. It became the
lighter desk with sunken wells, channel colours in place of the accent, ruled sections in place of
cards, sliders that are faders lying on their side, and the typeface of a radio broadcaster.

## Tokens

`crates/ui/ui/theme.slint` is the reference; no colour, size or duration is written elsewhere. One
exception: the gradients that model the materials of the drawn console, in `pages/console/`. Light
and gradients exist on that object only, never on the interface around it.

| Name | Value | Role |
|------|-------|------|
| `deck` | gradient `#222222`, `#292929`, `#323232` at 135 degrees | ground of the inner pages, lit like the deck of the drawn console |
| `desk` | `#2a2a2a` | ground of the Console page |
| `glass` | `#060606`, lines `glass-line` `#1f1f1f`, zero line `glass-zero` `#6a6a6a` | whatever shows sound: meters, curves, waveforms, search |
| `black` | `#000000` | the channel bar |
| `cheek` | `#1f1f1f` | navigation, like the side panel of a desk |
| `well` | `#121212` | only under a `Segmented` or an off `Switch` |
| `key` | `#3d3d3d`, hover `#4a4a4a`, pressed `#323232` | face of a dark key, always with its bevel |
| `white-key` | `#e6e6e6` | the one main key of a page, and the chosen segment |
| `red-key` | `#f0362a` | 48 V on, mute; text white bold |
| `legend` `legend-soft` `legend-faint` | `#f2f2f2` `#bdbdbd` `#9c9c9c` | text; contrast on the lightest deck 11.7, 6.8, 4.6 |
| Lamps | `green #35d05f`, `red #ff4b3e`, `orange #ff8a1f` | listening and live, mute and record, needs your agreement |

The Console page and the navigation keep the values of the first design under their own names:
`console-key`, `console-white-key`, `console-red-key`, `console-well`, `console-radius`,
`console-text-*`, `nav-key`, `nav-text`, `nav-small`, `nav-brand`. Nothing else uses them.

Greys are strictly neutral. Never beige, never gold.

### Type

Radio Canada (SIL Open Font License, embedded), drawn for the screens of a public broadcaster:
open shapes, full French coverage, figures of equal width so that readings do not jitter.

| Token | Size | Use |
|-------|------|-----|
| `text-small` | 13 | printed legends, secondary data; nothing is smaller |
| `text-body` | 15 | everything by default |
| `text-strong` | 17, `heavy` | names under knobs and faders |
| `text-value` | 19, 600 | the value of a `Select` |
| `text-section` | 28, bold | name of a part of a page; `text-section-compact` 24, `text-section-advanced` 20 |
| `text-title` | 44, bold, `tracking-title` -0.02 | the thing a page is about; `text-title-compact` 36 |
| `text-readout` | 108, bold, `tracking-readout` -0.03 | the gain in the knob |
| `text-clock` | 20, bold | the time of the channel bar |
| `text-large` | 24 | the large search field |

`text-head`, `text-page`, `text-label`, `text-figure` keep the sizes of the first design for the pages
that are not redrawn yet; delete them with the last of those pages. Weights: `regular` 400, `bold` 600,
`heavy` 700 for titles, names and values. Sentence case everywhere. Text is left aligned; numbers are
right aligned on their unit.

### Space and shape

A 4 px grid: `s1` 4, `s2` 8, `s3` 12, `s4` 16, `s6` 24, `s8` 32. Inside a group 8, between groups 16,
between sections 32. Radii: `radius` 4 for keys, `radius-glass` 8, `radius-frame` 10 for printed frames,
dialogs 8. `control` is 40 high (`control-main` 50 for the one main key, `control-compact` 36),
`control-small` 36. Nothing pressable is lower than 36, except the 24 px keys of the channel bar. Content
starts 28 px under the navigation and ends 32 px from the edge (20 and 20 when compact, under 1100 wide).

Three materials only: the body (`deck`), black glass (`Glass`) and keys. Grey wells and grey flat boxes are gone.
A printed white ring is the selected object (key, pad, bank, knob, show); a grey plate is the selected line
of text. Tick marks only where they carry a scale: decibels and the travel of a knob.

### States

| State | Treatment |
|-------|-----------|
| hover | keys get one step lighter; plain text and rows do not move |
| pressed | one step darker than at rest |
| focus | 2 px white ring, 2 px away from the control, keyboard focus only where possible |
| on | a lamp lights up: green, or the colour of the channel it belongs to; red when it cuts sound |
| disabled | legend at 40 %, no hover, still readable by a screen reader |
| unknown | an en dash, with the reason in a tooltip; never an invented number |

### Motion

Motion answers an action: a key darkens and a switch travels (`fast`, 90 ms), a cap, an arc or a value
changed from the console goes to its new place (`normal`, 170 ms, ease-out), Simple to Advanced on Channels
takes `open` (260 ms). A level never animates. Nothing moves on arrival, nothing loops except the record
lamp and a pad that plays. With reduced motion every
duration is zero and lamps stay steady.

## Tasks

The pages are drawn from what people do, counted in actions (press, key, drag) from any page.

| Task | Actions | How |
|------|---------|-----|
| Mute someone in a hurry | 1 | mute key of the channel, in the bridge or on the console; F1 to F9 |
| Record, pause | 1 | record key, in the bridge or on the console (on a Duo: the recorder zone of the drawn display); F12 |
| Set a microphone up | 2 | press the channel, drag the gain; phantom power asks once |
| Find why a sound is not heard | 0 to 1 | meter and mute are always visible; advanced mode shows fader, level and peak |
| Play a pad | 1 | the pad |
| Put a sound on a pad | 2 | "Add sounds", pick the file, "Send to bank"; or right click the pad, "Add a sound" |
| Put eight sounds on a bank | 3 | "Add sounds", select the eight files, "Send to bank" |
| Start a sound at once | 2 | press its pad, "Cut the silence" |
| Find a sound and play it | 2 | "Sound library" tab, type, play |
| Swap two pads | 1 | drag one pad onto the other |
| Copy a pad to another bank | 1 | drag it onto the bank with Ctrl held |
| Take the board to another computer | 3 | "Board", "Export the whole board", name the file; "Import a board" on the other one |
| Find a recording and play it | 2 | recordings, play |
| Save a show | 2 | shows, "Save show"; the name is proposed, the options come after |
| Bring a show back | 4 | shows, the show, "Restore…", confirm the changes |
| Undo a restore | 2 | "Undo…" in the message that ends it or on the Shows page, confirm |
| Know what changed since a show | 3 | shows, the show, "What changed since" |
| Change who hears what | 2 | mixes, the cell of the source and the output |

Rules that follow:

- Mute and record are one action away on every page. The console does not let a computer switch its
  emergency mute, so that one is only shown.
- Pressing a channel selects it everywhere. Right click on a part of the drawn console opens its menu;
  everything in a menu is also reachable without it.
- Double click gives the default back. Arrows adjust, Shift finer. The wheel adjusts what has the
  focus, or what is under the pointer where nothing scrolls. A reading can be typed over.
- What is dangerous asks once: phantom power, restoring, clearing. The rest is immediate.
- Nothing important needs hovering. What cannot be done says why at that place.

## Layout

Simple mode, Console page, and any other page:

```
+--------+--------------------------------+   +--------+--------------------------------+
| Console|   +------------------------+   |   | Console| 1     2     3    ...  V3  00:00|  meter bridge
| Channel|   | (o)  [ display ]  oooo |   |   | Channel| ----  --    ---             (o)|
| Pads   |   | ||||||           [][]  |   |   | Pads   +--------------------------------+
| Mixes  |   | ||||||           [][]  |   |   | Mixes  | Title                   action |
| ...    |   | ||||||           [][]  |   |   | ...    | Section   control    reading   |
|        |   +------------------------+   |   |        |           control    reading   |
| Simple |                                |   | Simple | ------------------------------ |
| Adv.   |                                |   | Adv.   | Section   control    reading   |
| status |                                |   | status |                                |
+--------+--------------------------------+   +--------+--------------------------------+
```

Advanced mode, Console page: scales and readings appear on the drawing and the selected channel
opens as a full-height strip on the right.

```
+--------+------------------------+---------+
|        | +--------------------+ | 1 Mic   |
|        | |      console       | |  | 0    |
|        | |   with readings    | |  | -6   |
|        | +--------------------+ |  = -12  |
|        |                        | gain 39 |
+--------+------------------------+---------+
```

The navigation shrinks to icons under 1100 px. A section puts its name in a left column of 160 px and
its content to the right, so that every control of a page starts on the same vertical; under 960 px
the name moves above. Content never exceeds 1120 px except matrices and the console.

### Simple and advanced

The switch is at the bottom of the navigation, always visible, and is remembered. Pages read
`Ui.advanced`. Simple mode shows what is needed to run a show, with words. Advanced mode adds
parameters, exact numbers, scales and technical details: nothing that was visible disappears. A setting that is changed but hidden in simple mode is still mentioned there.

## Words

- Name things as they are printed on the console: channel, pad, bank, listen, mute, show.
- A button says what happens: "Save show". The message that follows uses the same verb: "Show saved".
- Dialogs ask the real question and repeat the verb: "Clear this pad?", "Clear pad", "Keep pad".
- An error says what happened, then what to do. No apology.
- No subtitle that describes the page, no note that repeats the label. An explanation that matters
  for a decision sits next to it; the others go in a tooltip.
- Fader positions read in decibels with `level: true` or `Ui.level-text`, never in percent.
- No capitals, no middle dots, no long dashes. Units after a thin gap: `39 dB`, `80 Hz`, `00:15:03`.
- An assumed value is marked "to be confirmed" in advanced mode, once per section.

## Components

Import from `components.slint`. Values go in, callbacks come out: a component never changes the value
it was given, the page answers the callback. `k` is a `ButtonKind`, `t` a `ToastKind`, `g` a `Glyph`
from `Icons`. Every control has `enabled`, `label` (read aloud) and keyboard focus.

```
Button         text, icon: g, kind: k(normal main quiet danger), small, on, lamp, tip -> clicked()
IconButton     icon: g, label!, kind, small, on, lamp, tip -> clicked()
Key            text, icon, white, tone, bold, small, flat, over, down; out ink      the lit key both are made of
Touchable      label, tip, ring-radius; out hovered pressed focused -> clicked(), secondary-clicked(x, y)   base of every key
Switch         text, checked, lamp, small -> toggled(bool)             effective at once; lamp red if it cuts sound
Checkbox       text, checked -> toggled(bool)                   confirmed later
Segmented      options: [string], item-labels, item-enabled, item-tips, current, small
               -> selected(int)                                 2 to 8 short choices; a disabled one explains itself
Tabs           options: [string], current -> selected(int)      views of one page
Select         label, options: [string], current, placeholder, value-size -> selected(int)   small label, value in 19 bold, line under it
Slider         value minimum maximum step key-step decimals unit display tint origin graduations
               has-default default-value typed absolute show-reading reading-width
               -> moved(float) released(float)                  typed: false if display is in another unit
               small: smaller cap
Knob           as Slider, plus size (cap diameter, 100) show-text wheel     ring of the colour, 11 marks, name and reading under it
Fader          value.. as Slider, plus marker has-marker graduated read-only wheel cap-width   (first design: Console panel)
CapFader       as Control, plus u (cap px per unit, 0.43) ghost graduated; out top run middle
               a vertical fader with the cap of the console; ghost = outlined cap that follows another fader
Control        base of the three above: level: true for a fader position in dB; put(float), out dragging
               shown fraction text
NumberField    value minimum maximum step decimals unit display decrease-label increase-label
               -> committed(float)
Reading        value minimum maximum decimals unit display level editable text-entry alignment
               -> committed(float) text-committed(string)       text-entry: typed in the unit shown, read by the page
Meter          level hold clipping muted horizontal scale thickness track            level 0..1 over 60 dB
TextField      text placeholder icon error read-only clearable large input-type
               -> accepted(string) edited(string); select-all() copy-all()
TextArea       text placeholder most -> edited(string)          several lines, grows up to `most`; out focused
SearchField    as TextField, on black glass; large: 64 high, text 24, the first object of a page
Palette        colours: [color], names, current, columns, cell -> selected(int)
CurveView      curve area reference (path in a 1000 x 1000 box), tint, points: [CurvePoint{x y label value
               colour enabled}], columns rows: [CurveMark{at text strong}], selected,
               has-marker marker-x marker-y (live level, 0 to 1), reading (plate over the selected handle)
               -> point-moved(int, x, y) point-released(int) point-scrolled(int, +1/-1)
Page           column with the page margins;  PageHeader title { actions }
ScrollArea     limit spacing space-below space-right { column };  show(absolute-y) scrolls a window coordinate near the top
Section        title ruled stacked content-spacing { rows }
Field          label label-width row-height { control; Rectangle {} }
Fact           label value value-color
ListRow        text detail selected mark -> clicked()
Well Rule Label Legend Note Heading                             Tag text fill      Lamp text lit lamp
Dialog         title message confirm-text cancel-text confirm-label danger confirm-enabled dialog-width { extra content }
               -> accepted() cancelled()
ContextMenu    entries: [MenuEntry{id text glyph enabled danger rule reason}] menu-width { extra content }
               public open(x, y) close() -> chosen(id)       place once in the page, at its corner; x, y in page coordinates
SideSheet      open title sheet-width { column } -> closed()    width and height 100%, last in the page
Banner         kind: t(info success warning error), text { actions }
ProgressBar    value indeterminate tint label                   EmptyState title message { actions }
LevelGauge     level hold rms clipping known has-zone zone-from zone-to label reading
                                                                level over 60 dB with the zone to stay in
SourceIcons.glyphs[kind]  ExtraIcons.redo                       icons of the source kinds of the device crate
Tooltip { Tip { text } }                                        Icon glyph size tint weight    Logo size

Hardware, from components/hardware.slint (the materials of the console, drawn once):
ChannelKey     colour text selected cut small text-size; 48 x 48, 44 in strips, 24 high in the bridge
               selected: printed ring 2 px, gap 4 / cut: colour at 28 % on the deck
SideCap        u (px per unit, 0.36, small 0.22) over dragging focused enabled reading   the cap lying down
Cap, GhostCap  u, own   standing cap 58 x 120 units; GhostCap is its outline, `own` fades it into a white cap
Glass          black glass, radius 8, 3 px bezel drawn outside; children are clipped inside
RingKnob       u tint start end pointer over enabled marks   drawing of Knob: ring, arc, cap, pointer
GainDial       zoom meter meter-hold meter-clip meter-known zone-from zone-to show-scale scale-size
               + everything of Control (value 0..76, tint, has-default, default-value, label, wheel, read-only)
               -> moved(float) released(float); click the number to type it
RecordDial     zoom mode: RecordMode(rest recording paused copying playing) bars time sub glyph label tip enabled
               -> clicked(); the record key seen from closer, sixty bars for the seconds, the time inside
VoiceMeter     levels: [float] (25 values, [0] is now; empty draws it whole) reach fat flat flat-colour
               the Voice of the main mix, fifty bars, never recoloured nor stretched
Plate          text large   reading next to the pointer; large is the plate of the inner pages
LitKey LampKey KeyFace Print Disc Sweep KnobCap                 lower level drawings, also used by the Console page
```

State shared by the pages (`Ui`, from Slint or Rust): `advanced` (read only, except for the switch of the
navigation), `page` with the numbers of `Pages`, `status`, `live`, `wide`, `compact`,
`level-text(position)`, `level-number(position)`,
`parse-level(text)`, `unity` (0 dB), `notify(kind, text)`, `notify-action(kind, text, action)` with `toast-activated()`.

`Selection` (shared by every page, from `components.slint`): `channel` (physical channels, then virtual),
`pad` (slot in the bank shown, -1 for none), `output` (0 to 3 headphones, 4 speakers, 6 Bluetooth, -1 main
mix), `panel` (console panel open in simple mode), and `open-channel(i)`, `open-pad(slot)`,
`open-output(o)` which set the selection and change the page. `shell/selection.slint` keeps
`ChannelsPage.selected` and `PadsPage.selected-slot` in step with it, both ways; a page that has a
selection of outputs reads and writes `Selection.output`, and one that opens an object calls the
functions above instead of setting `Ui.page` itself.

`Control` also reports `tapped()` (press and release without moving), `refused()` (press on a
`read-only` control with `reports-presses`) and `refused-drag()`, so that nothing that looks like a
control is dead: say why where it was pressed.

To add a page: a number in `Pages`, a `NavItem` in `shell/navigation.slint`, a line in `app.slint` and in
`Page` of `app/src/cli.rs`. `--page gallery` shows every component in every state.

## Composing an inner page

Every inner page is a part of the console seen from closer: the same deck, the same printed white lines,
the same lit keys, caps, knobs and black glass, with one object first and the rest around it. The title is
the thing ("Input 1", "Applause"), not the page. The gesture says the kind of value: a knob for what is set
by ear, a fader for what is mixed or dimmed, a handle on a picture for a time or a frequency.

The ground is the window's own: `app.slint` paints `Theme.deck` under every page but the Console, and the
channel bar above it. A page is a `Rectangle` or a layout that starts 28 px below the bar. Do not paint a
background. Content is 28 px from the navigation and 32 px from the edge (20 and 20 when `Ui.compact`).
A change in `components/` touches every page: propose it in an issue first.

The title line of a page, the thing and its actions:

```slint
HorizontalLayout {
    height: 64px;
    spacing: 20px;
    ChannelKey { colour: strip.colour; text: strip.label; selected: false; }
    Text {
        text: strip.name;
        font-size: Ui.compact ? Theme.text-title-compact : Theme.text-title;
        font-weight: Theme.heavy;
        letter-spacing: Theme.tracking-title * self.font-size;
        color: Theme.legend;
        vertical-alignment: center;
        horizontal-stretch: 1;
    }
    Key { text: @tr("Before"); icon: Icons.eye; }
    IconButton { icon: Icons.undo; label: @tr("Undo"); }
}
```

Choices on a printed line, one white key at most:

```slint
Select { label: @tr("Source"); options: root.sources; current: root.source; selected(i) => { root.source-changed(i); } }
Key { text: @tr("48 V on"); tone: Theme.red-key; clicked => { root.ask-phantom(); } }
Switch { text: @tr("Voice"); checked: root.voice-on; toggled(on) => { root.voice-changed(on); } }
Key { text: @tr("Play"); white: true; clicked => { root.play(); } }
```

A value set by ear, with its name and its reading under it, and a value mixed on a lying fader:

```slint
Knob { label: @tr("Depth"); value: root.depth; tint: root.colour; display: round(root.depth * 100) + " %"; moved(v) => { root.depth-changed(v); } }
Slider { label: @tr("Brightness"); value: root.brightness; unit: "%"; has-default: true; default-value: 1; tint: Theme.legend; moved(v) => { root.set(v); } }
```

The gain of a channel, with its live level (`Strip.meter`, `meter-hold`, `meter-clip` are read from the
strip; `zoom` is 0.96 at 1280 by 800, 0.62 at 900 by 600, 0.45 in Advanced). The dial is 600 by 600 units of
`zoom` centred on itself; put its "-" and "+" keys, its name and the sentence under it yourself:

```slint
GainDial {
    x: 200px;
    y: 136px;
    zoom: Ui.compact ? 0.62 : Ui.advanced ? 0.45 : 0.96;
    show-scale: !Ui.advanced;
    value: root.gain;
    tint: root.colour;
    meter: strip.meter;
    meter-hold: strip.meter-hold;
    meter-clip: strip.meter-clip;
    meter-known: root.level-known;
    has-default: true;
    default-value: 30;
    moved(v) => { root.gain-changed(v); }
}
```

The dial costs nothing while the level moves: its unlit bars and its zone are two constant paths and the
lit bars one path picked by index in a table made at build time. Give it no more than one level source.

A display, a curve, a waveform or a search sits on black glass. `Glass` is exactly the size you give it (the
bezel is drawn outside, 3 px), so align the glass with the margins of the page:

```slint
Glass {
    height: 448px;
    CurveView { tint: root.colour; background: transparent; points: root.bands; curve: root.curve; area: root.area; reading: root.reading; }
}
```

A fader strip of Mixes and Computer (a vertical fader with the cap of the console), with its lit mute key:

```slint
VerticalLayout {
    ChannelKey { width: 44px; height: 44px; colour: root.colour; text: root.label; cut: root.off; }
    CapFader { height: 260px; value: root.level; level: true; ghost: root.follows; moved(v) => { root.level-changed(v); } }
    LampKey { u: 1px; width: 44px; height: 38px; on: root.off; lit: Hardware.mute; unlit: Hardware.mute-off; icon: Icons.muted; clicked => { root.mute(); } }
}
```

Rules for the parts you draw yourself: nothing under 13 px; grey text only where losing it costs nothing,
never below `legend-faint` on the deck; a state is never told by colour alone (an icon, a word, a ring);
pressable things at least 36 px; numbers with their unit; judge at 100 % and at 125 % interface scale.
A selected object is ringed in printed white (`ChannelKey.selected`), a selected line of text sits on a grey
plate (`Theme.nav-key` is the navigation's, a list row uses `Theme.key`). `--page gallery` shows every part
on two screens (`--size 1280x1700`).
