# Site design

Subject: a mixing desk. Reader: someone who owns a RØDECaster Pro II, runs Linux, and wants to know
in a minute whether this works and what is missing. Second reader: the person running the test campaign.

## Palette

The materials of the application (`crates/ui/ui/theme.slint`, `docs/design.md`), with a light version.
Greys carry no hue. Strong colour is either a channel or pad, or a lamp.

| Name | Dark | Light | Use |
|------|------|-------|-----|
| ground | `#2a2a2a` | `#ebebeb` | the page, matte like a desk |
| plate | `#141414` | `#ffffff` | what is sunk: code, fields, the patch bay |
| line | `#474747` | `#c6c6c6` | printed lines between rows |
| ink | `#f2f2f2` | `#141414` | text, main action, focus ring |
| ink-2 | `#bdbdbd` | `#4d4d4d` | secondary text |
| lamps | `#35d05f` `#ff8a80` | `#11702b` `#b81f15` | passed, failed |

The colours of the keys, pads and rings belong to the drawn desk, which stays dark in the light theme
because the console is black. The navigation marks the current page with one of them.

## Type

Radio Canada, the application's typeface, self-hosted, one variable file. 17 px text, 1.5 line height,
68 characters at most. Headings are set in 600 with tighter tracking; there is no second family.
Tabular figures wherever figures line up. Monospace only for commands and code.

## Home

```
+----------------------------------------------------------------------+
| OpenCaster                 Features  Docs  Downloads  Tests   Source |
|                      +---------------------------------------------+ |
|                      |   [ display            ]  (1) (2) (3) (4)   | |
| OpenCaster           | (REC)                  |  ( O )             | |
| A native desktop     +---------------------------------------------+ |
| application for      |  |=  |=  |=  |=  |=  |=    +-----+-----+    | |
| Linux that ...       |  ||  ||  ||  ||  ||  ||    | pad | pad |    | |
|                      |  []  ||  []  ||  []  []    +-----+-----+    | |
| Install on  Fedora   |  ||  []  ||  []  ||  ||    | pad | pad |    | |
| $ command     [Copy] |  oo  oo  oo  oo  oo  oo    +--<-----> -+    | |
|                      +---------------------------------------------+ |
+----------------------------------------------------------------------+
| (text scrolls)       | (the same desk stays, one part is lit)        |
| What each output     |                                               |
| hears + its page     |                                               |
+----------------------------------------------------------------------+
| Before you connect a console  | How far it has come                  |
+----------------------------------------------------------------------+
```

The desk lies on the page whole and in its real proportions, with a label next to it: the name, what it
is, how to install it. The page then explains the application by pointing at that same desk. While an
explanation crosses the reading line, its part stays lit and the rest goes dark; touching the desk
lights everything again. On a phone the desk stays at the top and the text passes under it.

The desk is an SVG in the proportions of the object (a 1658 by 1456 unit view, body 1626 wide,
strips every 164, fader travel 536, pads 142). It carries no logo, slogan or code of the maker. Light is
allowed on the object, for its satin body, bevels and lamps, and nowhere else on the page. Native
inputs and buttons lie over the drawing, so the keyboard and screen readers get real controls. With a
touch screen a fader is set by tapping its travel: dragging scrolls the page.

Without scripts the desk is a picture and every text, command and screenshot is still there.

## Test results

```
|            | E02 | E03 | E07 | E09 | E14 |
|            | Conn| Des | Pads| Show| Pack|
| static     | ooo | oo  | o   | oo  | oooo|   o  not run (outline)
| unit       | ### | ##x | ### |     |     |   #  passed  (solid)
| e2e        | o   | ooo | oo  | o   | oooo|   x  failed  (crossed)
| hardware   | oo  |     | ooo | oo  | oo  |
| checks run | 3/8 | 3/8 | 3/9 | 0/6 | 0/22|

E03 Design system
  o  E03-01  unit  what is checked                       Not run yet
     v opened: expected result, matched tests, message, duration, run
```

A patch bay: one channel strip per epic, one row per kind, one lamp per check. A lamp has a shape as
well as a colour. Under it, the log: one line per check. There are no statistic tiles.

## What was generic and got changed

A usual open-source page is a centred claim over a screenshot, then six feature cards, then a
copyable command, in dark grey with one bright accent.

- Claim over screenshot: replaced by the object itself with a label. A first version cut the console
  into pieces around a headline with two buttons; it no longer looked like a console and was dropped.
- Feature cards and tabs: replaced by one desk that the text points at, and by the parity table, which
  also says what is missing.
- One accent: there is none. Links are ink with an underline; the navigation lamp uses the colour of
  its own channel.
- Dashboard tiles on the test page: replaced by the patch bay.
- Page-load and scroll animation: none. The only motion is the signal in the meters, which can be
  stopped and respects reduced motion.
