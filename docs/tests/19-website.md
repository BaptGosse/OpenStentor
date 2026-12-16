# Epic 19: Website and test results page

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E19-01 | static | `bun run check` in `site/` | no error, no warning | to run |
| E19-02 | static | `actionlint .github/workflows/tests.yml .github/workflows/pages.yml` | no error | to run |
| E19-03 | static | every `uses:` in tests.yml and pages.yml | a 40-character commit SHA followed by its version | to run |
| E19-04 | static | `bun test` in `site/` | all pass | to run |
| E19-05 | static | break a table row of the test book, then `bun run book` in `site/` | stops with the file, the line and the reason | to run |
| E19-06 | e2e | start the Tests workflow by hand, twice | each run adds one file to the `test-results` branch, then Pages publishes it: two campaigns are listed | to run |
| E19-07 | e2e | start Pages with `Take the screenshots` made to fail | the site is deployed with the previous screenshots and a warning | to run |
| E19-08 | e2e | home page with the keyboard only: record, faders, pads | every control is reached, says its name on screen and changes the console | to run |
| E19-09 | e2e | every page without JavaScript, at 390 and 1440 px, light and dark | all text readable, nothing cut, no horizontal scroll of the page | to run |
| E19-10 | e2e | network log of every page | no request outside the site | to run |
| E19-11 | e2e | home page with a GPU, scrolled down then up, at 1440 and 1920 px, then at 320, 360, 390, 430, 539, 768 and 900 px wide and 640 to 950 high | the film at every width; the console never cuts, jumps or passes behind words; the way up is the way down reversed; 60 frames a second | to run |
| E19-12 | e2e | home page with reduced motion, with Save-Data, without WebGL 2, without JavaScript, at 390, 539 and 1440 px | one picture for each scene, none cut at its top or its foot, air between the scenes, the console note under its picture, no skip button | to run |
| E19-13 | e2e | `bun run stills` in `site/` | nineteen pictures and two social images in `static/stills` | to run |
| E19-14 | e2e | home page from Fedora, Ubuntu, Windows and macOS once a release exists | the button names the system and gives its file; what has no file is said to be in preparation | to run |
| E19-15 | e2e | first visit with a French browser, then choose English | French first, then English is remembered | to run |
| E19-16 | static | change `NAME` in `src/lib/brand.ts`, then build the site | the new name in every text, title and social image of the home page | to run |
| E19-17 | e2e | opening of the home page at 1280x720, 1440x900, 1690x930, 1920x1080, 2560x1440 and 720x560, ten positions from the top to the second scene | the ring is whole or goes out behind the console, the headline stays until the console covers it, the note about the console is whole | to run |
| E19-18 | e2e | `Skip the film` with the mouse, then with Tab and Enter, from three scenes | the last scene in under 1.2 s, no other scene seen on the way, the focus in it; the button then goes back to the start | to run |
| E19-19 | e2e | `WEBGL_lose_context` in the console of the browser, in the middle of the film | the pictures take the place of the film at the same scene, the skip button goes | to run |
| E19-20 | e2e | last scene of the home page, scrolled slowly down then up | the knob comes up alone and silent, each bar arrives as the pointer passes it, the mark ends as `assets/logo/openstentor-mark.svg`, the words then the console arrive, the picture holds still for a screen, nothing is cut by the edge of the next section | to run |
| E19-21 | e2e | closing section of any page, scrolled down then up, slowly then with a flick | the bars murmur, fall into step from the middle and form the official drawing; the way up is the way down reversed; no text below moves | to run |
| E19-22 | e2e | closing section at rest for twenty seconds, then a pointer or a finger over the bars | sentences separated by silences, the same on both sides of the middle; the bars near the pointer rise a little, and the page still scrolls under a finger | to run |
| E19-23 | e2e | closing section with reduced motion, with Save-Data, then without JavaScript | the drawing of `assets/logo/openstentor-voice.svg`, still | to run |
| E19-24 | e2e | `bun run pictures`, then `bun run build` in `site/`, with the screenshots in `site/screenshots` | six WebP files in `build/screenshots`, no PNG | to run |
| E19-25 | hardware | home page on an iPhone (Safari) and on an Android phone (Chrome), upright then sideways | every scene composed for the screen, one thumb gesture leads to the next scene, none is skipped by an ordinary flick | to run |
| E19-26 | hardware | the same, while the address bar folds and unfolds | nothing jumps nor is drawn again, the skip button stays over the home indicator | to run |
| E19-27 | hardware | the same, a tap on a pad, on a key and on the record button, then a scroll that starts on a pad | the tap lights the key and plays its sound, the scroll goes on and presses nothing | to run |
| E19-28 | hardware | the same, on a phone of five years or more, then in low power mode | the resolution goes down once or twice without being noticed, or the pictures take the place of the film; the phone does not get hot in two minutes | to run |
| E19-29 | e2e | home page at 390 px, left alone ten seconds on the pads scene | nothing is drawn any more, the first gesture sets it going again | to run |
| E19-30 | e2e | first load of the home page at 390 and 1440 px, recorded | the first picture and the first frame of the film are the same: no flash, no movement | to run |
| E19-31 | e2e | Features page at 390, 768, 1200 and 1440 px, light and dark | five pictures beside their words, readable, no title cut on its left; `What works today` leads to the right table | to run |
| E19-32 | e2e | `/legal/` and `/fr/mentions-legales/` at 320, 390, 768 and 1440 px, light and dark, reached from the foot of five other pages | the publisher, the host and the contents first; every link of the contents leads to its part; nothing cut | to run |
| E19-33 | static | `bun run build` in `site/`, with `{ form: 'anonymous' }` in `src/lib/legal/publisher.ts` | no name of the publisher on the two pages, the host and its address still there | to run |
| E19-34 | e2e | storage of the browser after a visit of every page and a change of language | no cookie, `site-language` in local storage, `sveltekit` keys in session storage, nothing else | to run |
| E19-35 | e2e | film at 320x568, 360x640, 390x844, 430x932, 768x1024 and 844x390 with touch, at 485x795 and 600x900 with a mouse, in both languages, with the bars of the browser shown and folded | between two scenes the console is whole; a scene shows its subject whole, under its words, never behind them; the voice crosses the left edge; the page of the channel is whole on its card, simple, then advanced; the skip button hides nothing that matters | to run |
| E19-36 | e2e | film at 496x820 with a mouse, notches of 100 and 120 px, one by one with pauses, then quickly, in Chrome and in Firefox | each notch moves the picture a little and softly, nothing seems stuck, the words stay in place | to run |
| E19-37 | e2e | home page with all the scripts blocked, then the file of the film alone, then with a font, a picture or that file never answering | the pictures with their words, complete, no skip button, no empty height; the film comes when it can | to run |
| E19-38 | e2e | publish a new version while a browser keeps the former page, so that the file of the film is missing | one reload at most, not seen, then the film; if the file is still missing, the pictures, and no other reload | to run |
| E19-39 | e2e | home page with the processor slowed 6 then 20 times, then a computer busy for seven seconds in the middle of the film | the pictures until the film is ready, then the film; a busy moment lowers the resolution, which goes up again later | to run |
| E19-40 | e2e | home page opened in a tab behind another one, then, in the middle of the film: reload, another page then back, `#record` and `#downloads` in the address, a window made wide then narrow | the same scene each time, first as its picture, then the film takes its place without a jump | to run |
| E19-41 | e2e | home page at 485 and 1280 px with the text at 200 % | the pictures stay when the words leave no room for the film; everything can be read | to run |
