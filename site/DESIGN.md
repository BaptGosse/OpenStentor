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
| everywhere | the camera steps back until the whole console stands on the table; the ring lies down around it, grows, and its circles leave it one after the other, out past the bars, as the sound goes out. Under the words, one small line names what it works with, the notice of the NDI mark and the link to the guides |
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
- The console is a wedge: 22 mm thick in front, 61 mm at the rear, its joint parallel to the table. Its face leans by 8.6 degrees
  towards the person, and the display by 13.3 more. In the scene the face lies flat at y = 0, so that the controls keep the
  coordinates of the drawing: it is the underside and the table that go down. Elevations are measured from the face.
- The ring that faces the visitor is always behind the console: whole, or hidden by the body, never
  over the display nor cut by the bar. The words of the opening are under the canvas for the same reason.
- The mark of the last scene is not drawn in 3D: `Mark.svelte` reads the bars, the cap and the pointer from
  the official file and turns the knob. `END`, in `journey.ts`, holds its moments.
- `Skip.svelte` stays at the foot of the window. It fades the picture out, jumps, and plays the last
  moment before the arrival: 0.9 s in all. At the end it goes back to the start the same way. Without
  the film there is no such button.
- `src/lib/home/film.ts` ties it to the page; `copy.ts` and `download.ts` hold the words.
- Each language is written for itself. Neither is the translation of the other.

### Light page, dark page

The same film, the same camera, words and lengths. Only the light changes, at once and at any place of the scroll: `Stage.light()`.

- By day the console is black on paper: large soft boxes, a shadow, a ring printed in ink.
- At night it is a black object in a dark studio (`NIGHT` in `model.ts`, `STUDIOS.night` in `stage.ts`). Narrow strips behind it and on
  its sides draw its edges; the sun is weak, so that its top stays black; the caps stay white. The lamps light more of the console, and
  a little of the table close to it (`table.ts`): light on a surface, never a halo behind the object. The ground is `--stage`, #26262b, not black. The ring
  is made of light.
- An edge thinner than a pixel is not lit: it would be dotted. On the body and the display, the line spreads and pales before that.
- Everything in the page takes its colours from `app.css`: `light-dark()` for a colour, `var(--day, …) var(--night, …)` for anything else.
- The pictures without film have a dark set, `*-dark.webp`, made for that ground and no heavier than the light one. The social pictures have one look.

### Phones, tablets, narrow windows

The home page is complete as its pictures, with or without scripts, and stays so at every moment. The
film is built and rehearsed out of sight, then takes the place of the pictures where the visitor is,
and gives it back when the context is lost, when the machine cannot follow, or when the words leave it
no room (a narrow window with large text). A missing file after a new deployment causes one reload at
most. The place in the page is kept as a moment of the film, since the film and the pictures have not
the same height (`place.ts`).

Three paths for the camera, mixed in between. Each object is fitted to the room its words leave, and
brought close to them but never behind:

- `narrow.ts`, for an upright window (up to 1:1): the whole film is composed for it, whatever its
  proportions. The console is whole between two scenes, a scene shows its subject whole under its
  words, and the application is a card with the page of a channel. Held sideways, the words stand
  beside the picture.
- `square.ts`, between the square and 1.3 times as wide as high: each object is measured against the
  room under its words.
- The wide film, from 1.3:1.

- In the scene of OBS the pads are a video switcher. `SWITCHER` and `CUTS` in `scenes.ts` say which pad holds which scene
  and when it goes on air; the 3D pads (`play`) and the pictures of the page (`Multiview.svelte`) both read them, so they
  change together. Red frame: on air. Green frame: next. In a wide window the pictures stand beside the pads, two by two like
  them. The words of a scene must leave 28 % of the height free in a narrow window, or the film gives way to the pictures:
  check the longest language at 360x640 and 667x375 after a change of text.
- Under a finger: shorter scenes whose words stay in place, a lighter drawing, keys that answer when
  the finger leaves them without having moved. What moves by itself falls asleep after a few seconds.
  With a mouse the scenes keep their length and the film follows the wheel softly.
- The picture is as tall as the window without the bars of the browser (`lvh`), the composition as the
  window with them (`svh`): nothing is drawn again when they come and go.
- The film starts from the very pictures it takes the place of: `--edge`, `--unit`, `--radius` and
  `--ring`, in `Home.svelte`, place the stills and the film alike.
- The resolution goes down by itself when frames come late, and up again, twice at most, once they have
  come easily for a while (`pace.ts`). Under 24 a second at the lowest one for several seconds, the film
  gives way to the pictures, at the same scene.
- Pictures without the film: reduced motion, Save-Data, no WebGL 2, lost context, no JavaScript, too
  slow, no room. `bun run stills` draws them, and the social images, from the same model; `STILLS_SCENE=<scene>` draws one scene alone. Each one ends
  by itself: the console whole, or cut by the sides of the window, never by its top or its foot.

## What must stay true

- The name of the project is in `src/lib/brand.ts` and nowhere else.
- The console is the design of its maker, shown to say what the software works with: no mark on it,
  theirs or ours, and the caption of the opening and the foot of every page say whose it is.
- Its display shows our own picture, never the home screen of the console. Pictures of settings are
  screenshots of the application, in the language of the page. `bun campaign/screens.ts BINARY` takes
  them all in `screenshots/<language>/`; `bun run pictures`, which the build starts, makes the WebP
  files the pages serve. Drawings of the interface can stand in for them.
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

Same type, grounds and bar, no other animation, except on the page of the logo. Features opens with five pages of the application,
large, one idea for each, then goes point by point. The tests page is a log: one lamp for each check, by epic
and kind, then the list. Light and dark, like the home page.

The legal notice, linked from the foot of every page, puts what the law asks for first. Who publishes
the site, and what is shown of them, is decided in `src/lib/legal/publisher.ts` alone; each language folder
(`src/lib/lang/<code>/legal.ts`) holds the words. `/credits/` shows the works of others the pages carry, and `/licences.txt` gives
their notices in one file: both are read from `src/lib/server/licences.ts`, so add a line there with any new one. A new request,
cookie or stored value changes the text of the notice too. `/licence/` says in plain words what the MPL 2.0 gives and asks and what
`TRADEMARKS.md` keeps; the answer of each case of reuse is in `src/lib/licence.ts`, never in a language. The foot of every page
groups its links in four, the application, its documentation, the project and the legal pages, above the list of languages and
the notice of independence.

## The page of the logo

`/brand/` tells how the mark was drawn and gives its files. Its idea is the gesture of the mark: **one turn of the knob, one drawing**.
The place in the page turns the knob once, backwards, to the first sketch, then once for each drawing that followed. What the pointer
has passed is the next drawing, what it has not is still the one before. At each stop the drawing is exactly its file. At the end the ring turns
its opening down, unrolls and becomes the fifty bars of the Voice. With a mouse, the hand on the knob turns it and the page follows.

- `src/lib/identity/turn.ts` reads every shape from the files: the sketches in `assets/logo/sketches`, the mark and the Voice. It cuts each ring in as
  many pieces as the Voice has bars and moves the pieces. `Story.svelte` ties it to the page, `Turn.svelte` draws it.
- The story says only what the guidelines, `docs/design.md` and the sheets of sketches say. A drawing that was set aside is shown without a reason when
  none was written.
- Reduced motion and no JavaScript: the mark, then each drawing beside its words.
- `campaign/brand.ts` makes the files of the kit in `static/brand` before each build: the drawings, their PNG, the guidelines, and an archive whose bytes
  depend on the sources alone. A drawing added to `assets/logo` goes in `kit.ts`: a test says so.
- The colours are pads to press, the calm ones are grounds that touch. What each is for follows the contrast table of the guidelines.

## Theme

System, light or dark (`ThemeMenu.svelte`). System is the default and follows the computer live; a computer that asks for nothing gets light
pages. The choice is kept in `site-theme`, as the language is (`keep.ts`), and `theme.ts` holds the rule. The script of the head of every page
(`src/lib/lang/inline.txt`, made by `campaign/language.ts`, its hash in the policy) writes `data-theme`, `color-scheme`, the two `theme-color` tags and the
condition of the dark pictures before anything is painted, then asks for the first picture of the home page, once, in the right theme. The style
sheet alone picks the word and the drawing of the switch, so that nothing moves when the scripts arrive.

In the bar, the word of the switch leaves under 64rem, the links under 44rem, the word of the download button between 44 and 49rem and under 32rem, the name of the
site under 23rem, the name of the language when the text is twice as large on a small phone. Each stays for screen readers.

## Languages

The site is written in English (`/`), French, German, Dutch, Italian, Spanish, Simplified Chinese, Russian
and Danish (`/<code>/`). `src/lib/lang/languages.ts` is the only list: code, name in itself, flag, tag,
`og:locale`, region of the formats, direction, script, typography. No component tests a language. The texts
of a language are in its folder `src/lib/lang/<code>/`, typed: a missing text does not compile, a page not
translated yet is named in `index.ts` and is not offered (no route, no `hreflang`, no sitemap line, links to it
lead to the English page). Radio Canada has neither
Cyrillic nor Chinese: Russian pages add Onest, Chinese pages Noto Sans SC cut to their characters
(`bun run fonts`), under the same font name, so that the letters of the film and the names drawn in the 3D scene
need nothing else. `PSEUDO=1 bun run build` adds `/qps/`, English longer by a third with accents, to try the
layout; it is never published. How to translate: `docs/translating.md`.

`?sample` on the home and downloads pages shows them with an invented release, with `bun run dev` only.

## Addresses, language, source and findability

- Every address inside the site is written with `link()` (`src/lib/link.ts`): it adds the base path and the final slash
  that GitHub Pages would otherwise redirect to. `bun run build` ends with `tests/build.test.ts`, which fails when a link
  has no slash, leads to no page, or when a French page links to an English-only page without saying so.
- **Neutral addresses.** The English address of a page (`/`, `/guides/`, `/guides/<slug>/`, `/features/`, `/docs/...`,
  `/tests/`, `/downloads/`, the legal notice) is the neutral one: it is shown to each visitor in their language, kept
  from their choice in the menu (`site-language`), else the first language of their browser that has the page, else
  English. Never test the user agent. The addresses with a language (`/fr/...`) stay for search engines (canonical,
  `hreflang` and sitemap unchanged, `x-default` is the neutral one) and for visitors without scripts; the neutral
  address is what the bar shows.
  - The script of the head (`src/lib/lang/inline.txt`, made by `campaign/language.ts`, minified, under 1800 bytes
    gzipped, its hash in the policy by `vite.config.ts`) is told by `+layout.svelte`, in `data-offered`, the languages
    that have the page and, where the slug differs, its address (`neutral.ts`, `tell`). On a neutral page it chooses
    (`chooseLanguage`, `choose.ts`) and leads there with `location.replace`, query and anchor kept, before anything is
    painted. A language chosen that lacks the page leaves the English one; a crawler asking in English stays.
  - Once the router has started (`afterNavigate`, `enter`), `showNeutral` (`lang/bar.ts`) puts the neutral address in
    the bar with `history.replaceState`, only when `neutralOf` says the neutral address would show this same page to
    this same visitor: a page opened at an explicit `/de/` address by someone whose language is another stays German and
    keeps its address, so that a reload does not change the language. The router's own shallow replacement is not used:
    it marks the history entry with the real address, and the Back key across anchors would then navigate again. The
    router's `page.url` may be either address, so the canonical address and the current link read `ownPath()`
    (`lang/here.ts`), never `page.url`.
  - The redirection hides how the visit began from the browser (`navigate`, not `reload` or `back_forward`), and from the
    router the history entry that holds the place of the page. The script hands both to the next page through
    `sessionStorage` (`site-arrival`, read and removed at once, valid a few seconds): the history state is put back
    before the router starts, and `arrival()` (`src/lib/arrival.ts`) gives the true kind of visit to the film
    (`Home.svelte`) and to the reload of `hooks.client.ts`, so that neither is fooled. Storage refused: the language still
    leads, only the place is lost. The key of the film's place is the language, not the address.
  - The menu and the foot list keep the choice (`switch.ts`) and link to the real addresses, the anchor with them.
    Links inside a page are real addresses as well; the bar shows the neutral one after the click.
  - Known quirk, Firefox only (161): from the second visit of a session, the first click on an anchor of a help page can
    load the real address in full instead of staying on the page (never with an English visitor, who has no redirection;
    the cause was not found, and it vanishes when a listener of the Navigation API is installed). The page, the anchor, the
    place and the neutral bar are the same afterwards, and Back and Forward work.
- `SOURCE_PUBLIC` in `src/lib/config.ts` says whether the repository can be read. While it is false no page links to
  it, its releases, issues or files, nor shows `cargo install --git`: a sentence says that the source code comes with the
  first version. The legal notice then needs a contact: the `email` of `PUBLISHER`; the build of the workflow
  (`SITE_PRODUCTION=true`) stops without one.
- Titles are 60 characters at most with the name of the site, descriptions 110 to 158, and a guide's title, heading and
  link are the same words, starting with what the reader wants to do. `/tests/` and `/docs/overview/` are `noindex` and
  out of the sitemap. `lastmod` is the day of the last check written in each guide. Structured data names the author as
  the person of the legal notice, has one `WebSite` block on the English home page, no FAQ and no rating.

## The tour

`/tour/` shows the pages of the application page by page, with the pictures that the Integration workflow takes in demo mode.
`bun scripts/screens.ts FOLDER` turns the `pictures` folder of its artifact into WebP files at two widths and a manifest in
`static/screens/`; the Pages workflow runs it before the build. A picture that is missing is left out and the page still builds.

- Each page of the tour has its picture in simple mode and, for some, in advanced mode, named `<theme>-<page>-1280` and
  `<theme>-<page>-1280-adv` after the loop of the workflow (`src/lib/screens.ts`).
- Some pages have more pictures, listed in `EXTRAS` with the name the workflow gives them after the theme: the Local network
  tab with a line on (`broadcast-network-on`) and the mixing desk of Broadcast (`broadcast-desk-1280`, `broadcast-desk-1280-adv`).
- The words of each page and of each extra picture are in `lang/<code>/tour.ts`: they say what the page shows, with the labels
  the application has in that language, and nothing that the picture does not show.
