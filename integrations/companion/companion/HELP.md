# OpenStentor (RØDECaster)

Controls a RØDECaster Pro II through [OpenStentor](https://github.com/BaptGosse/OpenStentor), the free companion application. The module talks to the application's WebSocket; it does not talk to the console directly, so OpenStentor must be running and connected to the console.

## Set up

1. In OpenStentor, open Settings, Remote control and turn on the WebSocket. It listens on `127.0.0.1`, port `9171` by default.
2. Copy the token: it is the file `api-token` in OpenStentor's configuration folder (`~/.config/openstentor/api-token` on Linux).
3. Add the connection in Companion: host, port, token. Leave the console number at 0 to follow the console shown in the application, or give the number of a console, as the application's console switcher counts them, to always drive that one.
4. To control from another computer, set `bridge_listen` in the OpenStentor preferences to an address that computer can reach, and use that address as host.

The status of the connection shows in Companion: OK, connecting, "token refused" or "cannot reach OpenStentor". When the application runs without a console, the connection is yellow and says what the console is doing (`searching`, `no_access`...).

## Actions

- **Channel: mute** and **listen**: on, off or toggle. Listen is for the physical channels.
- **Virtual fader: set the level** or **step up/down**. Physical faders cannot be written (a write was found to cut the sound).
- **Pad: press**, and **Pad: hold** for pads that play only while held: put "hold (button down)" in the button's down actions and "hold (button up)" in its up actions. Bank 0 means the bank shown on the console.
- **Pad bank: select** or **next/previous**.
- **Recorder**: start, pause, resume, stop, marker, plus one key that starts, pauses or resumes according to the state.
- **Recording player**: play a recording of the card, pause, resume, stop.
- **Soundboard of this computer**: play or stop a tile by name.

## Feedbacks

Channel muted, channel listening, pad playing, bank shown, recorder recording, recorder paused, connected (application and console). Two advanced ones: **Pad colour** paints the key with the colour of the pad on the console, and **Level bar** draws a meter (peak or RMS) or the fader level along the key's right edge. Meters need the application's audio capture; set "Level meter updates per second" to 0 to turn them off.

## Variables

`console_name`, `console_model`, `firmware`, `show_name`, `connection_state`, `recorder_state`, `recorder_elapsed` (mm:ss), `recorder_remaining`, `bank_current`, `channel_N_name`, `channel_N_label`, `channel_N_muted` (`MUTED` or `ON`), `channel_N_listening`, `channel_N_level` (percent), for channels 1 to 9, and `pad_N_name` for the 8 pads of the bank shown.

## Presets

Pages for Channels (mute, listen, virtual faders with rotary support, level meters), Pads (press, hold; names and colours follow the console), Recorder, Banks and Status. Drag the keys onto your pages. Pad keys follow the bank shown on the console; use the pad actions with a bank number for a fixed bank.

## Not available

The application's API does not expose OBS scenes, streaming, sharing of the sound on the network or loading a show, so the module has no action for them.
