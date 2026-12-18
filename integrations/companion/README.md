# OpenStentor module for Bitfocus Companion

Controls a RØDECaster Pro II from a Stream Deck or any other [Companion](https://bitfocus.io/companion) surface, through
[OpenStentor](../../README.md). It follows the application's WebSocket, so keys show the real state of the console: mutes,
listen, pad colours and playing pads, the bank, the recorder and its time, level bars, the scene of OBS on air (red) and in
preview (green), going on air, the sharing of the sound on the network and the channels of the mixes made on the computer.

This folder is licensed MIT (see `LICENSE`), unlike the rest of OpenStentor (MPL-2.0), because Companion's bundled modules
must be MIT. What the module does is described in `companion/HELP.md`, which Companion shows next to the connection.

## Use it

1. In OpenStentor, Settings, Remote control: turn on the WebSocket (port 9171 by default).
2. In Companion, add the connection "OpenStentor (RØDECaster)": host `127.0.0.1`, port, and the token from
   `~/.config/openstentor/api-token`. The status turns green once the application answers.
3. Open Presets, pick Channels, Pads, Recorder, Banks, OBS, On air, Network or Mixes, drag keys onto a page.
   For the OBS keys, turn on "Control OBS" in Settings, OBS (the application then knows the scenes); for On air, set up a
   destination in Settings, Streaming.

### Installing the module today

The module is not in Companion's catalogue yet. Build the package and load it as a developer module:

    cd integrations/companion
    npm ci
    npm run package        # writes openstentor-rodecaster-<version>.tgz

In Companion, use the module import of the Modules page with that `.tgz` (Companion 4 and later), or, for development,
point Companion's developer modules folder at this directory after `npm run build`.

## Develop

    npm ci
    npm run build      # tsc into dist/
    npm test           # vitest: encoding, state, reconnection with a fake socket, actions, presets
    npm run lint
    npm run check      # companion-module-check

Layout: `src/protocol.ts` (messages, palette), `src/client.ts` (socket, requests, reconnection), `src/state.ts` (the model
that events keep up to date), `src/session.ts` (client plus model, refresh logic), then `actions.ts`, `feedbacks.ts`,
`variables.ts`, `presets.ts`, `meter.ts` and `main.ts`.

The module only uses methods listed in `docs/automation.md`. It never writes `raw.*` or a physical channel's level. It
subscribes to the topics `obs`, `streaming`, `lan` and `mixes` and falls back to the topics of the console when the
application is older and does not know them.
