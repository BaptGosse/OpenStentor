# Site design

Reader: someone who owns the console and wants to know in a minute what the application does, then
to have it in one click. Second reader: the person running the test campaign.

The [brand guidelines](../docs/brand/OpenStentor-brand-guidelines-en.pdf) rule: Radio Canada, white,
mist and ink for nine tenths of the surface, violet for links and the main button only, colour where
something sounds, lights up or is touched. Values come from `assets/logo/tokens.css`.

## Home: one shot, tied to the scroll

The same 3D console stays on screen from the opening to the download. The scroll position alone
decides the camera, the light and the gesture, so going back up plays it backwards. The page scrolls
normally. Headlines arrive with the gesture they describe: their weight follows the fader or the
knob, their letters follow the pads.

| Scene | What moves |
|-------|------------|
| opening | the ring of sound breathes around the headline; the console slides over both, as over a printed page, and the ring goes out behind it |
| voice | the level line comes from the left into the key of the first channel: the key lights, the fader and the level wake up |
| faders | one cap slides the whole length of its slot, light gliding on it |
| mixes | the knobs turn, the ring lies down around the third one, clear of the large encoder |
| pads | the eight pads sink and light in turn |
| record | the lit key, then the camera lifts to the display |
| app | the application comes out of the display, simple, then advanced |
| setup | faders drop and lamps go out, then everything comes back |
| apps | the names of the applications appear over their faders, the game goes down |
| download | an empty ground, the knob alone comes up, turns, and each bar of the mark arrives as the pointer passes it, louder and louder; the mark takes its place, the words and the button arrive, the console rises and its keys light up in the colours of the bars; everything holds still for a screen, then the console goes down and the ground turns to paper |

```
 opening              a scene                app
+----------------+   +----------------+   +----------------+
|     .-''-.     |   |     Faders     |   | +------------+ |
|   ( headline ) |   |   Headline.    |   | | the window | |
|     '-..-'     |   |   paragraph    |   | | of the app | |
| ____console___ |   | [ huge part ]  |   | +------------+ |
+----------------+   +----------------+   +----------------+
```

- `src/lib/studio`: `model.ts` builds the console from measurements, `stage.ts` lights and draws it,
  `ring.ts` is the ring of sound, `journey.ts` holds the key positions of each scene, `sound.ts`
  the level line of the voice.
- The ring that faces the visitor is always behind the console: whole, or hidden by the body, never
  over the display nor cut by the bar. The words of the opening are under the canvas for the same reason.
- The mark of the last scene is not drawn in 3D: `Mark.svelte` reads the bars, the cap and the pointer from
  the official file and turns the knob. `END`, in `journey.ts`, holds its moments.
- `Skip.svelte` stays at the foot of the window. It fades the picture out, jumps, and plays the last
  moment before the arrival: 0.9 s in all. At the end it goes back to the start the same way. Without
  the film there is no such button.
- `src/lib/home/film.ts` ties it to the page; `copy.ts` and `download.ts` hold the words.
- Each language is written for itself. Neither is the translation of the other.

### Phones, tablets, narrow windows

The film depends on what the machine can do, never on the width of the window. `narrow.ts` holds a
second path for the camera: each object is fitted to the room its words leave, under them in an
upright window, beside them on a phone held sideways, and brought close to them but never behind.
Between an upright window (up to 1:1) and a wide one (from 1.3:1) the two paths are mixed.

- Under a finger: shorter scenes whose words stay in place, a lighter drawing, keys that answer when
  the finger leaves them without having moved. What moves by itself falls asleep after a few seconds.
- The picture is as tall as the window without the bars of the browser (`lvh`), the composition as the
  window with them (`svh`): nothing is drawn again when they come and go.
- The film loads once the page is there, and starts from the very pictures it takes the place of:
  `--edge`, `--unit`, `--radius` and `--ring`, in `Home.svelte`, place the stills and the film alike.
- The resolution goes down by itself when frames come late, never up again. Under 24 a second at the
  lowest one, the film gives way to the pictures, at the same scene.
- Pictures without the film: reduced motion, Save-Data, no WebGL 2, lost context, no JavaScript, too
  slow. `bun run stills` draws them, and the social images, from the same model. Each one ends by
  itself: the console whole, or cut by the sides of the window, never by its top or its foot.

## What must stay true

- The name of the project is in `src/lib/brand.ts` and nowhere else.
- The console is the design of its maker, shown to say what the software works with: no mark on it,
  theirs or ours, and the sentence under the opening says whose it is.
- Its display shows our own picture, never the home screen of the console. Pictures of settings are
  screenshots of the application. They go in `screenshots/`, as PNG; `bun run pictures`, which the
  build starts, makes the WebP files the pages serve. Drawings of the interface can stand in for them.
- Their name appears in plain text only, never in a headline nor before our name in a title. No
  comparison with other software.
- What is not ready is said to be in preparation.

## The closing section, on every page

Fifty voices become one. `Voice.svelte` reads the fifty bars from the official drawing. They murmur,
each at its own pace, then fall into step from the middle as the section comes to the middle of the
window, and form the drawing exactly. There, one voice speaks: `speech.ts` holds its sentences and
its silences, which travel from the middle to the ends, within 15 % of the drawing. The motto gains
its weight with the same scroll, in place. A pointer lifts the bars it passes over. Reduced motion,
Save-Data and no JavaScript: the drawing, still.

## Other pages

Same type, grounds and bar, no other animation. Features opens with five pages of the application,
large, one idea for each, then goes point by point. The tests page is a log: one lamp for each check, by epic
and kind, then the list. Light and dark; the home page is always light.

`?sample` on the home and downloads pages shows them with an invented release, with `bun run dev` only.
