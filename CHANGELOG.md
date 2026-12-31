# Changelog

All notable changes to this project are written here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project follows
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- GoXLR and GoXLR Mini (alpha), through GoXLR Utility: their drawing with faders and keys, the channel volumes, the
  routing, the microphone, the effects, the sampler and the profiles. Tried with a simulated GoXLR only.
- A show saved on a RØDECaster Pro II can be restored on a RØDECaster Duo, and the other way round: the inputs, the voice
  processing and the effects (they follow the source, whatever channel plays it), the master and the screen. Faders, mixes and
  pads stay as they are, and the comparison says so. Tried on the simulated consoles only.

### Changed

- OBS page: each function has its own switch and shows its settings only while it is on (video pads, scenes on ordinary
  pads, volumes on the virtual faders, dock). Nothing is assigned until you choose; one key, or one switch for the video pads,
  takes the scenes of OBS in their order. Cameras 1 to 6 can now be given any scene. What worked before goes on working.
- OBS page: a scene chosen for a pad is linked at once, without "Set up the pads". Choosing another bank, or turning the
  function off, frees the pads left behind.
- OBS: the transition chosen in OBS is used unless you choose a cut or a fade.

### Fixed

- OBS: with the video pads in the bank of the switcher, "Light the pads as the scene on air" could light the wrong pad.
- Settings, Storage: the card and the internal storage are named in your language.
- Settings, Wireless microphones: an empty receiver no longer says "probably None".
- Settings, Firmware: the versions of the parts of the firmware are named in your language.
- Console page in a small window: a long channel name no longer runs under the fader.
- Small windows, in the longest languages: the values of the channel details, the number of backups kept and the names of the
  network outputs are no longer cut, and what is on air is spaced out.
- Shows, restoring in a small window: the key that restores no longer runs out of the window.
- Shows, the list of changes: a difference too small to show reads "changed", no longer "from +2.2 to +2.2 dB".
- Channels and Shows: the values of the processing are written with the decimal mark of your language.
- With two consoles: after you show the other console, the mixing desk of the Broadcast page and the compositions of the OBS
  page answer again.

## [0.8.0] - 2026-12-20

### Added

- A dock for OBS served by the application: the scenes, the pads, the recorder and the mute keys in a Custom Browser Dock, on
  `127.0.0.1` only, behind a secret address of its own that "New address" replaces. Turn it on on the OBS page.
  On Linux, OBS has no browser docks under Wayland: the page says so, and the address opens in a browser window instead.
- Computer, Playback: each application shows the song or the video it plays in place of "Playing", when it tells the
  system (Linux, BSD and Windows): a web application no longer hides behind the name of its browser.
- Computer, Playback: "One line for each sound", in the menu of an application that makes several, moves, sets or mutes one
  tab of a browser and leaves the others alone.
- Computer, Playback: an application whose sounds go to different places says "On several channels".
- A lamp on the Broadcast entry of the menu says from every page that something is on air.
- An output of the local network that could not start, because its port was taken or the console was away, starts by itself
  once it can.

### Changed

- While the level of a source is dragged in a mix, the positions that come together make one write to the console, with the
  newest one, as the virtual faders already did.
- German, Dutch and Spanish speak to you in the same way everywhere, and French has one word for a channel of the console and one for
  a mix.

### Fixed

- The package for DragonFly BSD, missing from 0.7.0, is built again.
- Remote from a phone: a phone forgotten in the settings while its page was connecting could stay connected. It is cut too.
- Pads, small window: the banks under the pads were cut at the bottom of the page, always in Simple mode at 900x600.
- OSC feedback sent to a computer whose name is not found: the application waited for the name server when it opened, and could
  stay frozen. It now waits 1.5 seconds at most.
- Settings: a line with two rows of controls could be drawn over the text under it.
- Recordings, small window: the date of a recording was cut before its time. It is shorter there.
- Mixes, small window: the foot of the strips, with their level and their mute key, could not be reached. The strips scroll.
- Channels, small window, Advanced: the settings of the input stand beside the gain instead of an empty half, and the processors
  come right after.
- In the demo, the outputs of the local network and the mixes of this computer sent the sound of a real console when one was
  connected. They now send a made-up sound, and the intercom is refused there.

## [0.7.0] - 2026-12-20

### Added

- The low-latency RTP stream can be opened in VLC, which cannot open `rtp://` for this stream ("SDP required"): the RTP card has "Save a file for VLC" (writes `OpenStentor.sdp` into Downloads, then Media, Open File) and, with the HTTP sharing on, an "Open in VLC" address (`/rtp.sdp`, protected like the stream) to copy. Untested with VLC.
- Compositions (OBS, Compositions): a named list of steps that one press runs, kept on this computer. A step is a console action (mute, fader, pad, bank, recorder), an OBS action (scene, fade, take, cut, source, volume, media, studio mode), going on air, a software mix, a sound of the soundboard, and, in advanced mode, a wait or a question. They run in order on their own thread and stop at the first step that fails, with a sentence, unless "Go on after a step that fails" is on. A composition can be run from a MIDI trigger pad (Pads, Computer, Run a composition), from a video pad in place of its OBS meaning, from its own global keyboard shortcut, from the phone remote (a Compositions card), from Companion (an action and one key per composition), from the command line (`composition run`) and from the API (`compositions.list`, `composition.run`, `composition.stop`, `composition.answer`, the topic `compositions`). Untested on a console. See docs/compositions.md.
- Video pads drive OBS (OBS page, off by default): the video pads of the console (Camera, Scene, Media, Overlay, Control) switch scenes, restart or stop a media source, show or hide a source, fade to black, take the preview or cut in OBS, as a RØDECaster Video would. In the pad editor a video pad is chosen by the console's own five categories, with what each does in OBS beside it. "Make bank 8 the video bank" and "Show the OBS names on the console" go through the editor of a pad and can be undone; in advanced mode the video pads can be lit like the tally. Untested on a console.
- The Mixes tab of the Broadcast page is a mixing desk: a mix chooser (add, duplicate, delete, rename), one strip for each channel of the console with a fader in dB, a mute, an "in the mix" key, a meter and, in Advanced, a pan knob; a master strip with the meter of the mix and the limiter; chips saying which outputs send the mix shown; "Listen here" to check the mix on this computer (Linux). Advanced adds, for each channel, a gain, a high-pass filter, a three-band tone control and a compressor, and for the whole mix a delay of up to 500 ms, presets and a comparison of two mixes. Changes reach the outputs that run without restarting them. Nothing is written to the console.
- Every output has a visible "Mix" choice (the console's main mix or a mix of this computer) and "Make a mix for this", which makes a mix named after the output and sends it there. The RTSP and NDI outputs can now send a mix of this computer too. The radio's mix is visible in Simple mode with a meter beside "Go on air". The top of the Broadcast page says what is on air and with which mix. The radio still sends one mix to all its servers.
- While the console plays a recording, the Recordings page says that the sound goes to the console's own outputs (a capture shows it never reaches the computer over USB), so a silent computer is no longer taken for a bug. When the recording has a copy on this computer, "Listen on this computer" plays that copy; when it has none, "Copy and listen here" copies it and plays it when the copy ends.
- What the computer itself plays can be recorded for a pad on Windows and macOS as it already was on Linux. Windows records an output through WASAPI loopback (the default output first, the others as choices), with nothing to install and no permission to give. macOS 14.6 and later records the default output with a process tap, after asking once for "System Audio Recording Only"; a virtual loopback device (BlackHole, Loopback or Soundflower) is offered as well, and is the way on older systems, where the list says in one sentence how to route the sound to it. When there are several sources the pad panel lists each, and remembers the last one used. A failure to open the sound of the computer now says so, instead of naming the console.
- Recording the console's sound on this computer works on Windows and macOS: the Recordings page (main mix or every channel, one file each, one folder per take) and the recording of a pad read the console through the same shared stream as the network outputs and the radio.
- Several sound files can be dropped from the file manager onto the Pads page. They are put in name order (numbers by
  value, so `kick 2` comes before `kick 10`, because file managers give no reliable order of a selection), and fill the
  pads of the open bank from the one under the pointer. A pad that already has a sound is skipped; when some are in the
  way, the page asks "Replace the sounds of 3 pads?", and holding Ctrl while dropping replaces without asking. Files that
  are not sounds are named in one message, with the sounds that did not fit in the bank. The sounds go through the
  usual send, with one undo. Dropping several files on the soundboard of the computer adds them in name order too, and
  names what it left out. Slint 1.18 does not receive drops from other applications on its own, so the application
  reads them from the window system; if a system sends no pointer position, the sounds go to the selected pad. The
  "Add sounds" key still takes several files at once.
- The Recordings page says how the SD card is: "Card: 58 GB free of 64 GB, exFAT, healthy", or what is wrong and what
  to do (the card was not ejected properly, it reports errors, its lock switch is on, the computer and the console
  disagree on its size, it is almost full, the console cannot read it). What the computer can read of the card is
  read without writing anything.
- "Eject the card" on the Recordings page, when the console lends the card and no copy runs: the card is unmounted,
  its disk switched off (udisks on Linux, `diskutil` on macOS, the Shell "Eject" on Windows), and given back to the
  console. When a program keeps the card, nothing changes and the message names it where the system tells. Only the
  SD card can be ejected, never the pad storage.
- Global keyboard shortcuts on Windows, macOS and X11 desktops without the GlobalShortcuts portal: Settings, Keyboard
  shortcuts has a field for each action, where you record the keys (Ctrl, Alt or Super required, except for function
  keys); they are registered at each start. A pad can press a keyboard shortcut there too: on macOS OpenStentor asks for
  the Accessibility permission and says where to give it. Wayland without the portal still has no way, and the pages say
  so. Written, not yet run on Windows and macOS. Adds the `global-hotkey` and `enigo` crates.
- The automation interface reaches what leaves the application: `obs.state`, `obs.scene`, `obs.transition` and `obs.studio`
  (switch scenes, take the preview on air, studio mode), `streaming.state`, `streaming.start` and `streaming.stop` (go on
  air to the radio destinations, all or one), `lan.state`, `lan.share` and `lan.output` (the sharing of the sound on the
  network, each output), and `mixes.list` and `mix.strip` (mute, level and in or out of a channel of a mix on this
  computer). The topics `obs`, `streaming`, `lan` and `mixes` push their changes; they are asked for by name and are not
  part of "everything". The private link of the HTTP stream and the address of a radio server stay on the local socket,
  passwords and keys are never in an answer, and the network cannot turn on the intercom that plays into the console. A
  radio destination can be stopped alone. See docs/automation.md.
- The phone remote page has an "On air" key that starts and stops the radio stream and says how it goes, once a destination
  is set up.
- The Companion module drives them: OBS scene keys with tally (red on air, green in preview), take and studio mode, an "On
  air" key with its feedback, a "Share on the network" key, a mute key for each channel of a mix, with the matching
  variables and presets. An older OpenStentor without these methods still works with it.
- A Bitfocus Companion module (`integrations/companion/`, MIT licensed) for the Stream Deck and other control surfaces: mute,
  listen, virtual fader levels, pads (press and hold), banks and the recorder as actions; muted, listening, playing, bank,
  recording and connection state, the pad's own colour and a level bar as feedbacks; names, mute states and the recording
  time as variables; ready-made preset pages. It follows the application's WebSocket and reconnects by itself. See
  docs/automation.md.
- The network outputs, radio streaming, software mixes and the VBAN intercom work on Windows and macOS: the console's sound
  devices are read and played through the sound system, one stream shared by every output and closed with the last. The
  intercom plays into the console's output that carries the channel's name. Console devices at 44.1 kHz are said plainly (radio
  streaming follows their rate; the others need 48 kHz). See docs/local-network.md.
- Mixes on this computer (Settings, Remote control): OpenStentor makes mixes of its own from the console's multitrack
  channels, to choose exactly what each output sends and to leave channels out. Each mix has, for every channel, an "in the
  mix" switch, a level from off to +10 dB, a mute and a pan, a mono or stereo output and a limiter at -1 dBFS; Simple mode
  shows in or out and the level, Advanced the rest, with a meter on each channel and on the mix. A mix can be sent by the
  network outputs, by radio streaming (Settings, Streaming, "What is streamed") and, on Linux, offered to other software as
  a source named after it. Changes follow while the outputs run. Kept per console, never written to it. See
  docs/local-network.md.
- Sharing the console's sound on the local network (Settings, Remote control): one switch serves the mix as an HTTP stream
  that a browser, VLC, OBS, a phone or a television plays (MP3 128 or 320 kbit/s, or FLAC), with an address to copy, a private
  link and playlists. Advanced mode adds the codec, the bit rate, the channels sent, a user name and password, an allow-list of
  addresses, a low-latency RTP stream announced by SAP, and a VBAN intercom both ways (send the mix, play a stream into a
  channel of the console). Off by default, local network only. See docs/local-network.md.
- Two more ways to share the sound (Settings, Remote control, Advanced, off by default): an RTSP stream that VLC, ffplay and the
  Media Source of OBS open from an address (UDP or over the connection, several players, 16 or 24 bits, user name and password
  and a list of addresses), and NDI audio through GStreamer when its NDI plugin and the NDI runtime from ndi.video are installed
  (NDI's library is never bundled; the page says what to install). NDI® is a registered trademark of Vizrt NDI AB. See
  docs/local-network.md.
- Remote guests without RØDE's cloud: the Guests tab of the Computer page makes a VDO.Ninja room with a random name, gives the
  guest's link to copy, opens yours, and sends the host's browser (or any call application) to the Chat channel and to USB 1
  chat, a mix-minus. Also `openstentor guest invite`. See docs/guests.md.
- On Linux, each channel of the console can be offered to other software as a microphone of its own, named after what the
  application shows ("RØDECaster: Alice"): Computer page, Microphones tab, "Offer each channel to other software", off by
  default. OBS or a DAW lists the guest, not "Line 3". Nothing is written under `~/.config/pipewire`; the microphones
  disappear when the switch is turned off, when the console goes away and when the application quits.
- A pad can control OBS Studio (issue #13): switch the scene, start or stop the recording, start or stop the stream, through
  the WebSocket server of OBS (obs-websocket 5). The editor of the pad loads the scenes of OBS into a list; the address and the
  password are in Settings, OBS. Problems are told once, in plain words.
- The console as a video switcher (issue #45): Settings, OBS keeps a connection to OBS open and follows its events (scene on
  air and in preview, studio mode, recording, stream, audio inputs). A bank of pads switches the scenes (in preview in the
  studio mode), a take pad puts the preview on air with a cut or a fade, the pad of the scene on air is lit in the page and,
  if asked, on the console, and a virtual fader can move the volume of an input of OBS. New pad actions: show or hide a
  source, mute an input, save the replay buffer, take a screenshot, start the virtual camera.
- Recordings on the console (issue #8): the play key now pauses and resumes (checked on a RØDECaster Pro II, firmware 1.7.7),
  a strip shows the recording that plays with its state and time, and a key stops it. Moving around with the bar and the keys
  that go back and forward 10 seconds, and deleting recordings from the card (a key on each recording, or on the ticked ones,
  after a question that says it cannot be undone and whether a copy is kept), stay off until Settings, Under test turns them
  on. Automation: `recording.play`, `pause`, `resume`, `stop`, `seek` and `delete`, and `openstentor recording ...`. The
  console has no request to rename a recording, so none is offered.
- Streaming to a radio (issue #49): Settings, Streaming sends the main mix of the console to an Icecast, SHOUTcast or
  AzuraCast server, encoded here with ffmpeg (MP3 by default; Opus and AAC in advanced mode), from a pasted address, with a
  test of the connection, a state in words for each server, automatic reconnection and the show name as what is playing.
  With AzuraCast, the stations, the port and the mount point of the DJ account come from the server: only its address, a
  key, the station and the DJ account are asked.
- What is playing on the radio (Broadcast, Radio): the artist and the title that an application of this computer gives while
  it plays (a browser, a music player), or a title typed while on air; the show name comes back after. A line says what
  listeners see. Off until an application is chosen. Not on macOS, which does not tell it: there the title is typed.
- An output of the network with wrong settings (a port in use, a mix that was deleted, a missing password) does not start, and
  Broadcast says which one and why, with a key to its settings. On another page a notice says it once.
- Virtual channels, a tab of the Computer page between Playback and Microphones: one microphone made of the console's
  channels, shown as what goes in, what happens to it and where it comes out. Four ready-made starts make one with a key
  ("My microphones, cleaned", "Microphones and pads", "Everything", "Empty"). Channels are picked by their colour and
  number, with a level each, and go through the effects or are added after them as they are. Eight effects in an order
  you choose: low cut, noise reduction, noise gate, de-esser, equaliser, compressor, gain and limiter, one to three
  settings each in Simple and all of them in Advanced. The noise reduction (RNNoise) is the same on Linux, Windows and
  macOS and adds 20 ms. It comes out as a microphone for Discord, OBS or a call, and through the outputs of Broadcast: a
  virtual channel is a mix of Broadcast, Mixes. On Windows and macOS a virtual cable is needed for the microphone, and the
  page says which. Untested in a real call, on Windows and on macOS. See docs/virtual-channels.md.
- Channels, under Voice: "Clean this microphone for calls…" opens that tab for the microphone.
- API and command line: `mix.create`, `mix.channels`, `mix.effect`, `mix.offer` and `openstentor virtual`; `mixes.list` tells the
  effects.

### Changed

- Settings, Firmware no longer offers "Open RØDE Central" on Linux and BSD, where it does not exist. Every system now says to update on the console itself (Settings, System, Firmware update, with the console on Wi-Fi or Ethernet, and where to set a network up); Windows and macOS keep the link to RØDE Central. The page still shows "Update … available" when the console says so. Nothing is written to the console.
- A new page, Broadcast (after Computer), gathers the sound that leaves the computer, in four tabs: Radio (streaming to a radio server), Local network (sharing the sound on the network), Mixes (the software mixes) and Guests. The control of OBS and the compositions have their own page, OBS, right after it. They are no longer buried in Settings, Remote control, OBS and Streaming, nor in the Computer page. Settings keeps one line with "Open Broadcast" in each old place, and its search leads to the new page. The phone remote and the API stay as they were. `--page broadcast` and `--state broadcast-tab=N` open it from the command line.
- Moving around in a recording the console plays (the bar and the keys of 10 seconds) and deleting recordings from the console passed on a real RØDECaster Pro II, so they leave Settings, "Under test" and are always there. Deleting still asks first, naming the recordings and saying it cannot be undone. `recording.seek` and `recording.delete` and their command line forms need no switch any more (`recording delete` keeps `--yes`); the old names `player-seek` and `delete-recordings` are ignored.
- The Broadcast page says what each thing is for and what it is doing. The top line reads "On air" or "Nothing is on air",
  with a key that stops each output. Local network has one line per way of listening, in Simple mode too: what turning it on
  does and for whom, its state in words, its address with "Copy the address", and its settings opened in place. Radio opens on
  the key to go on air, then the servers as lines (state, "Edit", on air to this one only), with the editor on demand and the
  pasted address before the fields. The OBS page starts with its connection, Guests with two choices, and a composition runs from its line.
- Mixes says what it does. Under the title, a grey line tells who hears the output chosen ("What comes out of headphone socket 1 of the console, not of headphones connected to the computer.", "The stereo mix that the console records on its card.", "Sent to the computer on USB 1…") and what its mode means, in place of the sentence on the right about outlined and white caps. A first-visit note explains that the faders of the console make the main mix and that a change here never moves one (key "Understood", kept in `preferences.json`). While a channel is in listen mode, a warning says that the headphones play only the channels listened to, not the mix set here, with a key that turns listening off. Headphones and speakers show the two modes the console has; "Everything except itself" names the source it leaves out. The tip of an outlined cap says what moving it does, the message that follows says the output now has its own mix and the other sources still follow the console, the mute key of a strip says it only takes the source out of this output ("Off here"), the Recording output is a round key like the others instead of a red "REC", each output key shows its status as a tip, Profiles is no longer cut, and the tabs are "By output", "By source", "Missing sound", "Output settings" and "Matrix". `OutputKind::purpose` gives the sentence to other pages.
- The Playback tab of Computer no longer lines applications up as tall faders side by side: each console channel is
  a band, one under the other, and each application a single line with its key, its name, "Playing" with a lamp, a
  horizontal volume line, its reading and the mute key. Nothing scrolls sideways any more and a long name no longer
  widens a column. Playing applications come first; beyond two silent ones in a band, a line "{n} silent
  applications" folds them. An empty band says "Drag an application here", the channels without a fader share one
  line, and a search appears above eight applications. The volume line draws 0 to 150 % in Simple and Advanced with
  a mark at 100 %, and Simple still stops there. Dragging by the key, the menu, "Always here", mute and the presets
  are as before; "Always here" and "Plays on {device}" are written out in place of the lock and "Own output".
- A missing PipeWire tool is told once, as "A part of PipeWire is missing (pw-dump)", without backquotes and without
  a banner above the empty state that says the same.
- Computer, Microphones says what it is for. What the console prepares for calls and everything it plays come first with
  what each is good for, every program has its cable, also one that follows the system, and the jacks are dim while no
  program listens. "New combined source" and "Offer each channel to other software" are at the foot of Virtual channels,
  with how they differ.
- A mix of Broadcast whose "Offer to other software" is on is offered by itself, without the switch that offers every
  channel of the console.

### Fixed

- Two consoles, each in its window: a slow computer no longer freezes when they tell more than it can show.
- Computer, Playback: an application moved to another channel went back to its former line a moment later although its sound had
  moved, and an application that was closed stayed in the list. What PipeWire takes away is now forgotten.
- A text longer than its field (a key, a search) stays inside it and follows the cursor, instead of running over the page.
- Recordings, "On the card": the pause key of a recording that plays on the console now works. The rows were rebuilt at each position update of the console (every 50 ms), so a press on the key never reached its release; the rows are now updated in place. The player panel shows its keys first (back 10 s, pause, stop, forward 10 s), so they are no longer cut off, with the position bar below. The panel says where the sound goes (the console's headphones and speakers, not this computer) and offers a headphones key to listen on this computer, on the panel and on each recording: from the copy at once, from the same position, or after "Copy and listen here"; when the card cannot be lent, a line says why.
- Names and keys are no longer cut at 900x600 and in French: the pad name, the Speed knob, the Mixes banner and title, the Shows keys and note, and the console strip names.
- Computer, Microphones: a source whose microphones are gone was described by what was left ("Virtual fader 2 mixed as they
  are"). It now says which source it asks for and which input it hears instead.
- With two consoles connected, the two no longer restart each other's offered mixes.
- Channels: in narrow Advanced the gain dial and "Set the gain" come before the processing panel and the key is a normal one; the Voice tab no longer repeats Depth, Sparkle and Punch as bars above the three knobs; the arrange key reads "Arrange" from 1100 px wide; "Before" is "Unprocessed"; Simple says that the noise gate, compressor, EQ and effects are in Advanced mode.
- Console: the gain dial of the side strip fits its width and its lower edge is printed while it scrolls; pad names and strip names wrap on two lines before they are cut.
- Pads: the title steps down before the keys of the header lose their words ("Add sounds" always keeps its word), the bin is apart from the pencil, a disabled sound control says "Load the waveform first.", the kinds of pad have the legend "What the pad does", the handles of the waveform stay inside the glass and "Even loudness" no longer wraps.
- Settings reads better. The read-only rows (time zone, date and time, USB mode, locks, meters sent) have the height and
  text size of the other rows, a short value with its explanation in small type under it, and no longer run into
  each other; "Not sent by the console" replaces a long sentence. A section always opens at its title, the names of
  switches line up with the other rows, the clock switch carries its "not yet tried" line and a key to Under test,
  the theme reads "Theme 1, to be confirmed" with "Code 0" in Advanced, search results are smaller and the theme of
  OpenStentor is called "Theme", the green dot of Console says "Connected", and a line shows when the lists scroll.
- The same card no longer reads two sizes: one decimal size function (1 GB is a billion bytes, as printed on cards) serves
  Recordings, Settings, Shows, the pads storage and the card checks.
- Recordings: "Delete from the console" and the warning about deleting only speak when something is ticked, the
  destination keeps its last folder, the card bar is captioned "Card used", and a line under the record key says what a
  press does. The console display says "92 h left".
- Shows: thumbnails no longer print garbled numbers over the Voice, the keys of the open show stay whole and on screen,
  the note sits under the picture, "What changed since" reads "Compare with now", dates read like Recordings, and a
  finished restore no longer repeats itself in a message over its own page. The compact mode key always reads "Advanced".

## [0.5.0] - 2026-12-18

### Added

- Accessibility (issue #16). Settings, Appearance and language has "Size of the interface" (90, 100, 115, 130, 150 and 175 %;
  Ctrl and plus, Ctrl and minus and Ctrl and 0 work from anywhere), applied to each window as a whole, and "More contrast"
  (System, On, Off): text at 7 to 1, edges and signs at 4.5 to 1, a 3 px focus ring. The system wish is read from the
  appearance portal on Linux, the high contrast mode on Windows and "Increase contrast" on macOS.
- The application is made to be used with the keyboard alone (not yet tried that way by a person): one Tab stop for each list and choice, then the arrows; a context
  menu opens with the Menu key or Shift and F10; a tooltip shows on focus; dialogs and sheets keep the focus, close with Escape
  and give it back; a drag has a keyboard route (Alt and the arrows for pads and faders, a menu for applications). A key
  held down never unmutes, toggles twice, moves a fader by a jump or starts a recording.
  The arrangement of the faders keeps the focus like a dialog and gives it back; the colour popups take the focus and
  the colours are one stop with arrows; a search result in Settings moves the focus to its line; deleting a MIDI binding
  leaves the focus on the next one; the faders of the arrangement keep the focus when swapped; the output, source and
  effect lists are one stop each; a message that closes gives the focus back; a page that scrolls takes Page Up, Page
  Down, Home and End, and keys that stay down are announced as checked.
- Names, values and states for screen readers on the controls, messages and questions announced when they appear, level
  meters left out. Nothing has been tried with a screen reader yet.

- A notice that a newer version exists (issue #14). In About, and in Settings under About, "Look for a new version" asks the
  site once and says the result in one sentence, with a button to the download page; "Look once a day" is off until it is
  turned on, looks once a day at most, a minute or more after the application starts and never while a recording runs, and
  shows one quiet line, once for each version, only when there is something new. When a package manager will bring
  the new version (a repository of OpenStentor for dnf, zypper, apt or pacman), the sentence says so
  instead of offering a download. The Flatpak has no access to the network: it says so and opens the download page. `openstentor check-update` (also `--check-update`) prints the
  result and fails only when it could not look.
- A look is one ordinary HTTPS request to `openstentor.baptgosse.eu` for `version.json`, a file the site writes at each
  build from the latest published release. It carries the user agent `OpenStentor` and nothing else, is refused over 4 KB
  or if the version is not plain numbers, and downloads or runs nothing. The privacy page of the site and the "Updating"
  section of the installation guide say so, in the nine languages.
- New dependencies: `ureq` 3 with `rustls` (the `ring` provider, no `aws-lc-rs`, so no cmake or nasm) and the roots of
  `webpki-roots`, whose licence, CDLA-Permissive-2.0, `deny.toml` now allows.

## [0.4.1] - 2026-12-18

The application is the one of 0.4.0. This version adds the systems whose trial had not passed in time for it.

### Added

- RHEL 10, AlmaLinux, Rocky Linux and CentOS Stream: `openstentor-<version>-1.el10.<processor>.rpm`, x86-64 and ARM64,
  built on AlmaLinux 10. RHEL has no ffmpeg: the package only recommends it (EPEL or RPM Fusion).
- The repository `https://packages.baptgosse.eu` serves openSUSE and the RHEL 10 family too, each from a tree of its own.
- Flatpak for x86-64, beside the one for ARM64.
- Nix and NixOS: `flake.nix` is locked (`flake.lock`), has `nix run`, and a check that starts a NixOS machine with the
  module and looks for the program, the udev rule and the unit of the guard.
- OpenBSD 8.0 and NetBSD 11.1 have an archive, as DragonFly does. They open with the simulated console only:
  `docs/platforms.md` says why.
- Each of them was installed, opened on every page with the simulated console and removed on GitHub, in a container or a
  virtual machine, without a console.

## [0.4.0] - 2026-12-17

### Added

- The soundboard of this computer. The Pads page has a second side, "On this computer", beside "On the console":
  tiles in pages that you name, as many as you want. Each tile has a name, a colour, a sound of the library, a volume,
  and toggle, one shot or hold. Click or touch plays it, a playing tile shows how far it is and stops when pressed
  again, and Escape stops every sound. Add sounds by dropping files on the board or from the library, and move tiles
  by dragging or with Ctrl and the arrow keys. A sound whose file is gone is marked and can be given another.
- The sound of the board is heard on the usual output of the system, or on a channel of the console so that it reaches
  the stream. Nothing is written to the console.
- A tile can be played by a MIDI trigger pad of the console, by a global keyboard shortcut where the desktop offers
  them, by the command line (`openstentor sound play NAME`, `sound stop`, `sound list`) and by the local API
  (`sound.play`, `sound.stop`, `sounds.list`). A tile can be sent to a pad of the console, and a sound pad whose sound
  is in the library can be added to the board from its menu. If the pad already does something, the page names the
  action that goes and offers "Undo".
- Arrange the channels by dragging. The key at the top of the Channels page opens the faders of the console in
  their order, each with its number, colour, icon, source and the name you gave it, and beside them the sources that
  are on no fader. Drag a source onto a fader, a fader onto another one to change places, or a fader onto the list
  to free it. The same works by pressing one and then pressing where it goes, and with the keyboard.
- Nothing is written while you arrange. The changes are listed ("Fader 3: Music instead of Game"), and when a source
  would be heard as soon as it arrives, the page asks before it applies anything and says why: a fader that is up and
  not muted, a fader whose place the console does not tell (a free one, or a physical one that reads down and has not
  moved since the console was connected), a channel in listen mode, or a source with its own level in a mix. A
  microphone is named as a risk of feedback. The page also says what stays with the fader (gate, EQ, compressor,
  de-esser, preset, pan, mute) and what goes with the source (gain, 48 V, microphone type, colour, mix levels).
- The changes are then written one at a time, in an order that never asks for a source on two faders. If a source is
  changed on the console meanwhile, or the console disconnects, the rest is not written and the page says how far it
  went. A console does not answer a write, so OpenStentor asks it for its whole state once at the end and compares:
  the page says "Channels arranged" only when the console has what you asked for, and otherwise says what it has, or
  that it did not answer. One undo brings the former arrangement back, with the same question.
- Keep an arrangement of the faders under a name, for each console, and bring it back later. "As on a new console"
  gives the assignment of the guides (Pro II: inputs 1 to 4, Bluetooth, pads, USB 1, USB 1 chat, USB 2; Duo: inputs
  1 and 2, Bluetooth, pads, then the same three).
- A setup guide for a person who has just plugged the console in, in six steps that can each be skipped: the language
  and theme of the application; the console, its model and firmware; the microphones, with the 48 V and the gain
  assistant; the headphone model of each output; the arrangement of the faders; then what was set, a proposal to
  save the console as a show, and three places to go next. It writes only through the controls of the other pages,
  with their questions and their undo (48 V is never turned on without asking first), and nothing is written by
  moving between steps. Starting a new show stays on the console: OpenStentor creates, erases and resets nothing
  there.
- The guide opens by itself once, at the first start on a computer with no preferences and no console ever met, when
  the first console answers. It never opens by itself for somebody who already uses OpenStentor. It opens again from
  Settings, Appearance and language, and from About.
- A portable program for Windows, `openstentor-<version>-windows-<processor>-portable.exe`, in one file for each
  processor, for a USB stick or a computer where one may not install. When its name ends in `-portable.exe`, or when
  a folder `OpenStentor-data` stands beside it (also for the `.zip`), everything it writes (settings, shows,
  recordings, pad sounds) goes in that folder, and nothing in `%APPDATA%`, `%LOCALAPPDATA%` or the registry. Start
  at login is off and says why, and the data of earlier versions is not copied. What you delete goes to a `Trash`
  folder in it. When the folder cannot be written the program says so and keeps the usual folders. Settings lists the
  folder and opens it. When another copy of OpenStentor is already running, that one answers, and the portable program
  or the command line says which.
- More Linux distributions, each tried in a container of its system on GitHub (install, `openstentor --version`, every
  page with the simulated console without a graphics card, update from the previous release, removal), without a
  console:
  - openSUSE Leap 16.0 and Tumbleweed: `openstentor-<version>-1.suse.<processor>.rpm`, x86-64 and ARM64.
  - Alpine and postmarketOS: `openstentor-<version>-r0.<processor>.apk`, made from the musl build, and
    `openstentor-openrc-<version>-r0.<processor>.apk`, the OpenRC service of the freeze guard, which starts one guard
    for each console that is plugged in.
  - Void Linux: `openstentor-<version>_1.<processor>.xbps` for glibc and musl, with a runit service for the guard, and a
    template for void-packages. Slackware -current: a SlackBuild. Gentoo: an overlay with a source and a binary
    ebuild.
  - Flatpak, on ARM64 for now: `OpenStentor-<version>-aarch64.flatpak`, built offline from `Cargo.lock`, with only
    the permissions the application needs, and `flathub-manifest.sh` to make the submission to Flathub. Snap:
    `snap/snapcraft.yaml`, with `raw-usb` to connect by hand.
- The download page finds a distribution by its name (Ubuntu, Zorin OS, Pop!_OS, Bazzite, AlmaLinux, openSUSE
  Tumbleweed, CachyOS, SteamOS, postmarketOS and more), gives the file and the command of its family, and says when
  the base is too old. The same table is in the installation guide.
- FreeBSD and DragonFly. FreeBSD 14 and 15 have a package (`.pkg`) for x86-64, and FreeBSD 14 for ARM64; DragonFly has
  an archive. On FreeBSD the console is controlled as on Linux; the level meters, recording,
  the SD card and moving applications between channels are not offered there. DragonFly opens with
  the simulated console only: `docs/platforms.md` says why. Everything was tried in a virtual machine, without a console.
- None of the functions of this version that act on the console has been tried on a real console yet.

### Changed

- The rpm, deb and Arch repository has a new address, `https://packages.baptgosse.eu`, shared with other programs, and
  the installation commands changed with it: `baptgosse-release` for the rpm, `[baptgosse]` for pacman. The computers
  that added the former one for the 0.2.0 move there with their next update.
- Choosing a source in the list of a channel, linking or splitting a stereo pair, and "Put it on a fader" on the Mixes
  page go through the same plan, the same question and the same last check as arranging the channels. Nothing is asked
  when nothing can be heard (fader known to be down, or channel muted); when something can, the question names the
  source and the reason before anything is written. A source that is on another channel leaves it, or changes places
  with the one that was here, and the page says so, instead of playing on two channels.
- Taking back or making again a change of source asks first when the source would be heard at once, and does nothing
  when it would put one source on two channels.
- The name you gave a channel now follows its source when that source is put on another channel, and comes back with
  it when it returns. Renaming a channel, or emptying its name, only changes the name of the source it plays.
- A raw write of `channelInputSource`, from the local API (`raw.set`) or the command line (`raw set`), says why it is
  refused without `unsafe` (`--unsafe`) when it would put a source on two channels or bring it where it is heard at
  once.

### Fixed

- Review of the network code. The HTTP and RTSP servers answer only the addresses of the allow-list, or the local network
  (and the 100.64.0.0/10 block of Tailscale) when there is none; taking access away cuts the listeners and RTSP sessions
  at once; failed tries are counted for each address, with a waiting time that grows, and RTSP closes after a refusal or
  three 401; a slow RTSP client is dropped instead of holding back the others. The password is kept as a salted hash (an
  older one is asked for again) and the user name cannot contain a colon. The HTTP stream accepts HTTP/1.0 and HEAD. The
  announced packet time is the real one. Mix ids stay in range. VBAN samples are held between -1 and 1. The name given to
  `avahi-publish-service` cannot pass for an option. Turning NDI off no longer waits for GStreamer; NDI detection, the list of
  ffmpeg encoders and the lookup of a destination name no longer block the window. The AzuraCast key goes only to the
  server it was saved for and never in clear to a remote one; an endless radio answer is cut at 8 KiB; address detection
  has one 8 second budget; the passwords file is not read every 300 ms. The network no longer sees the address of a radio
  server (a destination is "Destination N" or its name), a paired phone cannot subscribe to the `obs`, `lan` and `mixes`
  topics and must tap twice to go on air. Programs are no longer searched in empty or relative entries of `PATH`.

- The progress page of the MSI no longer cuts the foot of the line "Status: Creating shortcuts".

## [0.3.0] - 2026-12-17

### Confirmed on a real console

- Muting, listening, the virtual faders, the pads, sending sounds to pads, boards, the sound library, recording a
  sound onto a pad, and cutting and exporting recordings, with a RØDECaster Pro II on firmware 1.7.7.

### Added

- Names for the channels. Press the title of the Channels page, type "Alice" or "Guest", press Enter: the name
  is shown wherever the channel is named (the bar at the top, the Console page, Channels, Mixes, the recorder of
  the pads, the Computer page, the messages, the MIDI bindings, the command line and the files of a recording
  made channel by channel). It is kept on this computer, for each console and each channel, and never written
  to the console. Emptying it gives the name of the source back. The name belongs to the source the channel
  played when you gave it: with another source on the channel the name waits (one line says so) and comes back
  with the first source. A long name is cut with "…" and its tooltip tells it whole.
- The command line and the local API find a channel by the name you gave it: `openstentor channel Alice mute`.
  A number always means the position. `channels.list` has a `title` field with the name, and a name given to one
  channel and played by another is `ambiguous_channel`.
- Pads, MIDI trigger: a pad can act on this computer. The editor of the pad has "On this computer": nothing,
  play a sound, press a keyboard shortcut, run a command, or do an action of OpenStentor. The choice is a
  binding of Settings, MIDI bindings, found by the message of the pad, so it shows there and can be edited
  there. A sound comes from the library, plays on the usual output or on a channel of the console (so that it
  reaches the stream), with a volume, toggle, one shot or hold, and a key that stops every sound; several play
  together. A shortcut is recorded by pressing it and pressed through the RemoteDesktop portal of the desktop,
  which asks once. Two pads that send the same message are told, with a free number to use. The page says
  everything the pad runs: the bindings that answer it besides its own, an action that stayed on the message it
  sent before, and that nothing runs while "Run the bindings" is off, which only you turn on. "Nothing" has an
  undo on the page. It only works while OpenStentor runs, and the editor says so with a link to the background
  setting. None of it has been tried on a real console yet.
- Settings, MIDI bindings: an action "Stop all sounds of this computer", and the sounds and shortcuts set from
  a pad are listed and kept as they are. A binding made from a pad answers its console only.
- Mix profiles on the Mixes page: save what an output plays under a name and bring it back on any output. A
  question lists every source with its level in dB before anything is written, those that become louder than now
  first and marked, and it is asked again if the mix changes meanwhile. Only values the page already writes are
  written, with the same consents, and no own level goes past the top of the scale. The page says that the
  output plays the profile once the console has it whole; when only a part got there it says which, and its Undo
  takes the mix back in both cases, even after a disconnection.
- Wireless microphones: Settings has a "Wireless microphones" section and the Channels page a card, for the
  channel that plays Wireless 1 or 2. Each receiver says whether a transmitter is paired and connected, its
  battery, whether it is muted and whether it records, as far as the console sends them, and what to do when none
  is there. Nothing has been read from a real transmitter yet, so the meaning of these values is the best reading
  of their names; the signal figures are shown as sent in advanced mode because their scale is not known. The
  serial numbers stay hidden until "Show the serial numbers" is pressed, and never reach a log or an export.
  Nothing is written, and pairing is left to the console.
- Settings, Network and Bluetooth: a first line says what the console is connected through, a sentence says what
  to do when nothing is (no cable and Wi-Fi off, Wi-Fi not joined, password refused, no phone connected), and
  the Wi-Fi signal line says that the console does not send it. Names and addresses stay hidden until asked and
  passwords are never read.
- Settings, Calls: each line reads Free, Connecting, In a call or Call about to end, and the account says
  "None" when none is filled in. In advanced mode the figures of a busy line are shown as the console sends them.
  Nothing is written.
- Settings, Behaviour: Date and time says that the console does not send the date, the time or whether it sets
  them by itself; the daylight saving is shown in advanced mode. The 24 hour clock and the clock on the home
  screen can be chosen, but have never been written to a real console: they stay locked until Settings, Under
  test, "Clock format and home screen clock", is switched on, and until then the restore of a show leaves them as
  they are and says so. The time zone and the theme are shown and not
  changed, because only one zone is named and the theme numbers have no known meaning.
- A sample rate for exports in advanced mode: as recorded (the default), 44.1 or 48 kHz. Opus is always written
  at 48 kHz and MP3 never above it; a WAV is only copied as it is when its rate does not change.
- Pads, effects: the reverb size (five, named 1 to 5) and the robot type (three, named 1 to 3) can be chosen, and
  the robot level is shown. Choosing them has never been tried on a real console: it stays off until
  Settings, Under test, "Reverb size and robot voice", is switched on. The robot level is only shown by the
  pad editor, because what it does is not known; copying, moving or swapping a pad, a new effect pad and a board
  import still carry its value along, and a board import refuses any value outside the range of its property.
- Faders: a unity mark at 0 dB on the faders drawn in Mixes, Computer and the Console page, with a second one
  facing it; both thicken when the cap is on it, and the lowest mark turns long and red when the fader is at
  zero. Nothing is written.
- Mixes, Settings: the output delay of the main mix has "-100 ms" and "+100 ms" keys beside the field, which
  goes by the millisecond up to 2 seconds. The console keeps a single delay, so there is none per output.
- Pads: the bar that shows how far a sound has played now has a track, so that it reads as progress on the
  Pads page and on the Console page.

### Changed

- Settings: "Console name" is now "Console model", since the console only sends its model and not a name given
  by a person.

### Fixed

- Settings: changing a setting no longer brings back the folders of sounds and the interface mode of when
  OpenStentor was started. A preferences file that cannot be read is left alone, with a message, instead of being
  replaced by the defaults at the next change.
- Settings, MIDI bindings: opening and saving a binding no longer cuts the arguments of its program at every
  space. An argument with spaces is written between double quotes.
- Mixes, Undo: moving a fader no longer stops the undo of a source that has its own level. When a mix was really
  changed since, Undo keeps the step and asks, with the levels it would bring back, instead of dropping it.
- Mixes: nobody starts to hear themselves by surprise. Copying an output to one that leaves its own source out
  (Chat, Bluetooth, a caller), in "everything except itself" or in its own choice, keeps that source off and says
  so, and so do resetting it and bringing a profile back, however many times. Switching that source on,
  "Everything", the button of the Check tab and an Undo that would bring it back ask first.
- Mixes: when the console does not take a source off its fader, only the steps of that drag are dropped instead of
  being sent at the next action. A source switched off meanwhile is switched off, and mutes, the ducker and the
  other settings no longer wait behind it.
- Mixes: "now has its own choice of sources" and "Listening is off" are said once the console has it, no longer
  when the key is pressed.
- Without a graphics card the drawn console, its knobs, its record key and its keys keep their round shape and
  flat colours instead of square gradients.
  On Windows without OpenGL 2 the flat colours are used too when the system itself draws the window with the
  processor, not only after `--renderer software`.
- The dot of the chosen source is in the centre of its circle in the pad recorder.
- Pad recorder: when the console is read again, the source you chose stays chosen even if two channels have
  the same name.

### Known limits

- Gain reduction is not shown, in Broadcast metering or elsewhere: the console sends no value for what the
  compressor, the gate and the de-esser take away. The test book has a line that looks for one.

## [0.2.0] - 2026-12-17

### Added

- Nine languages for the application: it follows the language of the computer, which Settings, Appearance and
  language can change at once; `--language CODE` sets it for one session. The texts are in `translations/`, the
  translators' guide is [docs/translating-app.md](docs/translating-app.md).
- Pads: record a sound on the computer from what the console sends over USB (the main mix, one channel, or on Linux
  the sound of the computer), cut it, name it and put it on a pad.
- Desktop notifications, few and each with its switch in Settings, Notifications: the console went away during a
  recording, the recording space is nearly full (less than 15 minutes, once), a recording ended (with its length
  and a button that opens the copy), a long copy or export finished while the window is not in front, and the
  console is back (off at first). Nothing is said about what you have just done in the window, and only the
  first two speak while a recording runs. Linux uses the service of the desktop, which a Flatpak may call;
  Windows shows a toast and macOS uses `osascript`.
- Global keyboard shortcuts: start or stop recording, marker, mute everything (a second press puts back what
  was muted), mute a channel, a pad of the bank shown, listen. Where the desktop has the GlobalShortcuts portal
  (GNOME 48 and later, KDE) you choose the keys in its dialog; none is set at first. Elsewhere Settings says
  so and gives the command of each action with a Copy key.
- The command line: `record toggle`, `mute-all [on|off|toggle]` and `pad shown N`.
- The icon of the notification area says a recording, everything muted or a console away, in the words of your
  language, and its menu starts or stops the recording, mutes everything and adds a marker. Settings says plainly
  that GNOME shows no icon without its extension.
- Recordings on this computer open on a calm detail view: the waveform, computed once in the background and kept in
  the cache folder, listening from any place, jumps of 15 and 30 seconds, a speed from 1x to 2x that keeps the pitch,
  and the markers of the recording shown on the waveform and in a list.
- Cuts that never touch the original: cut the start, the end, or a passage in the middle, with a short list kept
  beside the copy, undo and redo; playback jumps over what is cut and the export applies the cuts with a short fade
  at each join.
- Export with a volume made for the place it goes to (podcast apps, mono podcast, video sites, or as recorded, with
  the peaks under -1 dB, measured then applied in two passes), the title, author, show and cover written in the
  file, the markers as chapters where the format has them, several recordings in one go, a progress bar, Cancel and
  a check of the room left on the disk.
- Rename a copy on the computer (its cuts and cover follow it) and move it to the desktop's trash.

- Windows: an installer with an interface of its own in nine languages, which replaces 0.1.0 and keeps your shows, and
  `openstentor-<version>-windows-setup.exe`, one file for x86-64, ARM64 and 32-bit computers. MSIX packages are ready
  for the Microsoft Store and not published yet.

### Changed

- The rpm, deb and Arch packages suggest a font with the Chinese characters, without installing it,
  and the Flatpak may talk to the desktop's notification and tray services.

### Fixed

- Windows: the application of 0.1.0 closed as soon as it was opened. Its main thread now has the room it needs.
- The recordings already on the computer can be opened, cut and exported while no console is connected.
- The name of an empty pad is no longer cut.

### Known limits

- Still a beta. Pad recording, editing and export, notifications and shortcuts were written and tried against the
  simulated console; none of it has been seen on a real console yet.
- GNOME shows the icon of the notification area only with its extension "AppIndicator and KStatusNotifierItem
  Support"; the global shortcuts need the GlobalShortcuts portal (GNOME 48 and later, KDE).
- The Chinese interface needs a font with the Han characters on the system.

## [0.1.0] - 2026-12-17

The first public version, a beta. It works with a RØDECaster Pro II on Linux first. Most of it is written and tested
against the built-in simulated console; what was tried on a real one is listed in the
[README](README.md#what-works-today).

### Added

- The Console page: the RØDECaster Pro II drawn live, with faders, mutes, listen keys, pads, the record key and
  level meters, a simple mode and an advanced mode.
- Channels: sources, microphone gain, 48 V with a warning, the gain assistant, and every voice processor with its
  curve, presets saved on the computer, and a comparison before and after.
- Pads: every pad type, sounds sent from the computer and converted to the console's format, trim and fades,
  boards to copy, move, swap, import and export, a sound library with preview, and the sound of a pad, a bank or
  the whole board saved to the computer, whole or cut at the limits of the pad (`openstentor pad save`).
- Mixes: the routing of every output, custom mixes, headphones, monitor and Bluetooth, ducker, emergency mute,
  output delay and multitrack options, and a line that says when the listen mode may hide a mix from the
  headphones or the speakers, with a key to turn it off.
- Recordings: record, pause, marker and stop, copy to the computer with a check of every file, multitrack
  tracks, export as FLAC or MP3, recording the console's USB multitrack on the computer.
- Shows: save the console to a file without credentials, a library with notes and tags, comparison, automatic
  backups, and a restore that previews every change, in stages, with an undo.
- Computer: which application plays on which console channel, rules remembered per application, combined sources
  and microphone noise reduction (Linux, through PipeWire).
- A light and a dark theme, and a "System" choice that follows the desktop (light when it says nothing), also with
  `--theme`.
- Settings: the console menus, the application, remote control, MIDI bindings, the freeze guard, "Under test"
  switches, and a diagnostics report without personal data.
- A connection that recovers from unplugging, a console restart and computer sleep, with a full resync, and one
  running instance.
- The freeze guard: a small service started by udev for each console, and a check that refuses to open a console
  that nothing protects, with a helper for the kernel setting (`openstentor-protect`).
- The command line (`openstentor`), a local JSON-RPC socket, WebSocket and OSC (off by default), MIDI input and
  output, shell completions and a manual page.
- Several consoles recognised and chosen from the window, and a RØDECaster Duo drawn and supported in the code.
- `--demo` and `--demo duo`: a simulated console that never touches your own data folders.
- Packages and builds: rpm, deb, Arch, AppImage, Nix, Flatpak manifest, archives for Linux (glibc and musl, five
  processor families), `.msi` and `.zip` for Windows, a universal `.dmg` for macOS, checksums with build provenance, and signed rpm, deb
  and Arch repositories that follow the release by a few days.
- The website, with guides and the test results page.

### Known limits

- Restoring a show, importing a board and deleting unused files are off until you switch them on in Settings,
  "Under test", because they have never been tried on a real console.
- Setting the level of a physical channel from the computer is refused unless you switch it on there: writing it once
  cut the sound of a real console.
- Windows and macOS builds have never been started on a real machine, and have no freeze protection of their own.
- The interface is in English only. Translations are in preparation.
- No Wi-Fi, Bluetooth or call settings yet, and no firmware update: that stays with RØDE's tools.
