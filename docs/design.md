# Interface design

OpenCaster is used next to a mixing desk, often while something is being recorded. The interface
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
| Desk | `#2a2a2a` | page background |
| Cheek | `#1f1f1f` | navigation, like the side panel of a desk |
| Well | `#141414` | anything sunk: fields, tracks, meters, lists |
| Key | `#414141` | anything that can be pressed |
| Legend | `#f2f2f2` | text, caps, main action, selection |
| Lamps | `#35d05f` `#ff4b3e` `#ff9a1f` | listening and live, mute and record, paused and caution |

Greys are strictly neutral. Never beige, never gold.

### Type

Radio Canada (SIL Open Font License, embedded), drawn for the screens of a public broadcaster:
open shapes, full French coverage, figures of equal width so that readings do not jitter.

| Token | Size | Use |
|-------|------|-----|
| `text-small` | 12 px | printed legends, secondary data |
| `text-body` | 13 px | everything by default |
| `text-strong` | 14 px, bold | reading next to the pointer |
| `text-section` | 15 px, bold | section names |
| `text-title` | 20 px, bold | page name |
| `text-readout` | 34 px | one reading per page at most, such as the recording time |

Two weights: `regular` and `bold`. Sentence case everywhere. Text is left aligned; numbers are right
aligned on their unit.

### Space and shape

A 4 px grid: `s1` 4, `s2` 8, `s3` 12, `s4` 16, `s6` 24, `s8` 32. Inside a group 8, between groups 16,
between sections 32. Keys and wells have a radius of 3, the display 6, dialogs 8. Controls are 32 high,
26 when `small`. Clickable things are never under 26 px, 32 for the ones used live.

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

Motion answers an action: a switch travels (`fast`), a sheet opens (`normal`). Nothing moves on
arrival, nothing loops except the record lamp and a pad that plays. With reduced motion every
duration is zero and lamps stay steady.

## Tasks

The pages are drawn from what people do, counted in actions (press, key, drag) from any page.

| Task | Actions | How |
|------|---------|-----|
| Mute someone in a hurry | 1 | mute key of the channel, in the bridge or on the console; F1 to F9 |
| Record, pause | 1 | record key, in the bridge or on the console; F12 |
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
parameters, exact numbers, scales and technical details, at the same places: nothing that was visible
moves or disappears. A setting that is changed but hidden in simple mode is still mentioned there.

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
Touchable      label, tip, ring-radius; out hovered pressed focused -> clicked(), secondary-clicked(x, y)   base of every key
Switch         text, checked, lamp -> toggled(bool)             effective at once; lamp red if it cuts sound
Checkbox       text, checked -> toggled(bool)                   confirmed later
Segmented      options: [string], item-labels, item-enabled, item-tips, current, small
               -> selected(int)                                 2 to 8 short choices; a disabled one explains itself
Tabs           options: [string], current -> selected(int)      views of one page
Select         options: [string], current, placeholder -> selected(int)
Slider         value minimum maximum step key-step decimals unit display tint origin graduations
               has-default default-value typed absolute show-reading reading-width
               -> moved(float) released(float)                  typed: false if display is in another unit
Knob           as Slider, plus size show-text wheel             compact places
Fader          value.. as Slider, plus marker has-marker graduated read-only wheel cap-width
Control        base of the three above: level: true for a fader position in dB; put(float), out dragging
               shown fraction text
NumberField    value minimum maximum step decimals unit display decrease-label increase-label
               -> committed(float)
Reading        value minimum maximum decimals unit display level editable text-entry alignment
               -> committed(float) text-committed(string)       text-entry: typed in the unit shown, read by the page
Meter          level hold clipping muted horizontal scale thickness track            level 0..1 over 60 dB
TextField      text placeholder icon error read-only clearable input-type
               -> accepted(string) edited(string); select-all() copy-all()
TextArea       text placeholder most -> edited(string)          several lines, grows up to `most`; out focused
SearchField    as TextField
Palette        colours: [color], names, current, columns, cell -> selected(int)
CurveView      curve area reference (path in a 1000 x 1000 box), tint, points: [CurvePoint{x y label value
               colour enabled}], columns rows: [CurveMark{at text strong}], selected,
               has-marker marker-x marker-y (live level, 0 to 1)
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
