# Epic 51: Companion module (Stream Deck and control surfaces)

A Bitfocus Companion module in `integrations/companion/` (TypeScript, MIT) that drives the console through the application's
WebSocket: actions, feedbacks, variables, presets and a level bar. Reference: `docs/automation.md`, section "Stream Deck and
control surfaces (Companion)". The unit rows were run with Node 24 and npm 11 on the development computer; the rest has not
been run: nothing was tried against a real Companion, a Stream Deck or a console.

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E51-01 | unit | `cd integrations/companion && npm test`: requests are JSON-RPC 2.0 with the console added, answers, errors and events are parsed, bad frames refused (`test/protocol.test.ts`) | all pass | to run |
| E51-02 | unit | The state reducer: `state.get`, `pads.list`, `consoles.list` and each event topic update channels, pads, bank, recorder, connection and meters (`test/state.test.ts`) | all pass | to run |
| E51-03 | unit | The client against a fake socket: subscription, calls and API errors, timeout, doubling backoff capped at the maximum, reset after a good connection, 401 told apart from unreachable, keepalive drop, stop (`test/client.test.ts`) | all pass | to run |
| E51-04 | unit | The session: full read once subscribed, events applied, reread on a bank change and on events of another console, state forgotten when the link drops (`test/session.test.ts`) | all pass | to run |
| E51-05 | unit | Actions send the right methods and params (toggle from the known state, level steps clamped, pad edges, bank 0 is the bank shown, recorder by state); feedbacks, presets (every id exists, palette colours, hold on the button up), variables and config (`test/definitions.test.ts`, `test/meter.test.ts`) | all pass | to run |
| E51-06 | static | `npm run build`, `npm run lint`, `npm run check` in `integrations/companion` | no error | to run |
| E51-07 | static | `npm run package` writes a `.tgz` holding `main.js`, `companion/manifest.json`, `companion/HELP.md` and `LICENSE` | the file exists | to run |
| E51-08 | e2e | Run `openstentor --demo`, turn on the WebSocket, point a script of the module's `Session` class at it: `state.get`, one event of each topic and `channel.mute` round trip | model matches the application, mute changes | to run |
| E51-09 | e2e | In Companion 4, load the `.tgz`, add the connection with a wrong token, then the right one, then quit the application and start it again | statuses: token refused, OK, cannot reach, then OK again by itself within 30 s | to run |
| E51-10 | e2e | With the demo application, drag the Channels, Pads, Recorder and Banks presets onto a page and press them | mute keys turn red, the pad key takes the pad's colour and turns white while it plays, the bank key lights, the REC key shows the time | to run |
| E51-11 | hardware | Stream Deck: press a pad key set as "hold" on a pad that plays only while held | plays while the key is down and stops on release; undo: nothing to undo | to run |
| E51-12 | hardware | Stream Deck+: turn the dial of a virtual fader preset on a real console | the fader moves in 3 % steps and the key bar follows; **care**: only virtual faders are written | to run |
| E51-13 | hardware | Level bars with the real console playing music, meters at 5 per second | bar follows the channel, red above about -6 dBFS, CPU of Companion stays low | to run |
| E51-14 | hardware | Press the REC key on a real console with a card, then again to pause and resume, then the Stop key; **care**: starts a recording on the card | state and time follow; undo: delete the take on the console | to run |
| E51-15 | unit | The model keeps OBS, going on air, sharing and mixes up to date from `obs.state`, `streaming.state`, `lan.state`, `mixes.list` and their events; the client subscribes to the four topics (`test/state.test.ts`, `test/client.test.ts`, `test/session.test.ts`) | all pass | to run |
| E51-16 | unit | The actions for OBS, going on air, sharing and mixes send the right methods and params (scene by name, take, studio mode, toggle from the known state, one destination or all, one output, strip mute, in and level); the feedbacks and presets only use what exists, the OBS preset keys follow the scenes (`test/definitions.test.ts`) | all pass | to run |
| E51-17 | e2e | In Companion with OBS and the demo application: drag the OBS page, press a scene key, switch studio mode on, press another | the key of the scene on air is red, the one in preview green; the keys are named after the scenes of OBS and follow when scenes are added or renamed | to run |
| E51-18 | e2e | Drag "On air" and "Share on the network" presets and press them (**care**: the first goes on air to the destination of the application) | the key lights while live and when sharing, shows trouble when a destination fails, and turns off when the stream stops; the mix keys mute and unmute a channel of a mix | to run |
