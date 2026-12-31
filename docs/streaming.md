# Streaming to a radio

OpenStentor sends the main mix of the console to a radio server: Icecast, SHOUTcast, or an AzuraCast station
(which is an Icecast or a SHOUTcast server underneath). The mix is read from the console's USB audio on this
computer, encoded here, and sent from here. Nothing goes through RØDE's cloud and nothing is written to the console.

Where: Broadcast, Radio tab. It is off until you press **Go on air**.

## What you need

- `ffmpeg` with the encoder of the format you choose (`libmp3lame` for MP3, `libopus` for Opus, `aac` for AAC). On
  Fedora the `ffmpeg-free` package has no MP3 encoder: use the `ffmpeg` of RPM Fusion. If it is missing the page says so.
- The console connected by USB, with its USB audio on (the same capture the recorder and the level meters use).
  Streaming reads the main mix only, whatever the multitrack setting.
- A password for a source: the one of the Icecast or SHOUTcast server, or the password of a DJ account in AzuraCast.

## The simple way

1. **Where do you stream?** AzuraCast, Icecast or SHOUTcast.
2. Paste the address you were given. `icecast://source:password@radio.example:8000/live` fills the type, the
   address, the port, the mount point, the user and the password. `shoutcast://radio.example:8000` fills a SHOUTcast
   server. The address of an AzuraCast station or panel (`https://radio.example/public/my_station`) switches to AzuraCast.
3. **Test the connection**: connects, then disconnects at once. It says in words what the server answered. For
   SHOUTcast it also finds out whether the server is version 1 or 2 (from `/statistics?json=1` and `/7.html`).
4. **Go on air**. The state is shown in words: connecting, live for 1:23 at 128 kbit/s, "Refused: wrong password",
   "Refused: the mount point is already in use", "The server is unreachable. Trying again in 8 s".

The default is MP3, 128 kbit/s, stereo: every server takes it and every player reads it. Opus, AAC, the bit rate,
several servers at once, the source user and the description of the radio are in advanced mode.

## AzuraCast

Give the address of the panel and an API key (AzuraCast, your account, API keys; it is kept in a file only you can
read). **Find my stations** calls `GET /api/stations` and lists each station with its frontend and mount points.
Pick one, then the mount point whose format you want (the stream takes its format and bit rate).

AzuraCast does not let anyone read the password of a streamer back, so make a DJ account (the station, Streamers/DJs,
Add) and type its name and password here. The connection goes to the DJ port of the station, which
AzuraCast gives (8005 for the first station, 8015 for the second): the name, the description and the website stay those of
the station, so they are not asked.

## Several servers

In advanced mode **Add another server** keeps one more destination. One `ffmpeg` runs per format and bit rate, and
every destination that uses it reads the same encoded stream: two Icecast servers in MP3 128 cost one encode.

## Streaming a mix of this computer

Broadcast, Radio: "Mix" (in Simple mode too), with "Make a mix for this", which makes a mix named "Radio" and streams it. By default it is the main mix of the console. It can be one of the mixes
made on this computer (docs/local-network.md, "Mixes on this computer"): for example a radio mix without the fader that
carries the chat, with the music a little lower. The mix is computed in Rust from the console's multitrack channels, as
stereo at 48 kHz (a mono mix is sent on both sides), and read by the same encoders and destinations as the main mix, so
everything below applies. Changing a level while on air is followed at once, without a break in the stream. Deleting the mix
ends the stream with "No console is sending audio to this computer." Radio streaming opens its own read of the console for
this: it does not share the capture of the network outputs. The mix is one for the whole stream: every server of the list
gets the same one. To send another mix elsewhere at the same time, use an output of the local network (NDI, HTTP, RTSP): the
top of the Broadcast page says what is on air and with which mix, and the meter of the mix is beside "Go on air".

## Now playing

The **show name** is sent to every server that can take it. **What is playing** gives a better title while you are on
air: choose an application of this computer (a browser on YouTube Music, a music player) and its artist and title are
sent while it plays, or type them and press "Show it"; the show name comes back when the music stops. The line under it
says what listeners see now. The applications tell it to the system for the media keys (MPRIS on Linux and BSD, the media
controls of Windows); macOS does not let a program ask, so only the typed title is there. Nothing is sent until you choose
an application. In advanced mode the name of the sound of the soundboard
that plays can be sent while it plays, and the show name comes back after. An Opus stream in Ogg carries its title
inside the stream: Icecast's metadata call does not apply to it, so no title is sent for Opus.

## When the connection breaks

A destination that loses its server waits 2 s, then 4, 8, 16 and 30 s at most, and tries again, and starts the
sequence over after a connection that held for 30 s. A wrong password or a format the server refuses is not tried
again: it is shown, and you fix it. If the console goes away, or `ffmpeg` stops, everything stops and says why.
Quitting OpenStentor stops the stream.

"Go on air when the console starts recording" (advanced, off by default) puts the stream on air when the recorder
of the console starts and stops it when the recording ends, if it was that recording that started it.

## How it works, and why

| Kind | Protocol | Port | Title |
|------|----------|------|-------|
| Icecast | `PUT /mount` with Basic `source:password`, `Expect: 100-continue`; `SOURCE` (HTTP/1.0) for servers before 2.4, tried when `PUT` is refused | the port of the listeners | `GET /admin/metadata?mount=…&mode=updinfo&song=…`, same Basic authentication; not for Opus |
| SHOUTcast 1 | the password on a line, then `icy-` headers after `OK2` | the port of the listeners plus 1 | `GET /admin.cgi?pass=…&mode=updinfo&song=…` |
| SHOUTcast 2 | the same legacy exchange, the password written `password:#stream` | the port of the listeners plus 1 | `GET /admin.cgi?sid=…&pass=<administrator password>&mode=updinfo&song=…` |

SHOUTcast 2 has a binary source protocol of its own that is not documented in public detail. What DNAS 2 documents
is that it still takes version 1 sources on the next port and that they name a stream with `:#id` after the password.
That is what is used.

ffmpeg writes the encoded stream on its standard output and OpenStentor opens the connections itself, instead of
giving ffmpeg an `icecast://` address, because that is what gives several destinations from one encode, the title
call, a reconnection with a backoff that does not restart the encoder, and a state per destination. For Ogg, the
header pages are kept and sent first on every new connection.

## Safety

Off by default, started only by a key (or by the recording, if you turned that on). Passwords are kept in
`streaming-secrets.json` and `azuracast-key` in the settings folder (mode 0600), never in `preferences.json`, `streaming.json`,
a log or an error. The connection to the radio server is not encrypted by OpenStentor: a password sent to a server across the internet
crosses it in clear text unless the server is reached through a tunnel; Icecast's TLS port is not supported. The
AzuraCast API key is kept with the server it was typed for (scheme, host and port) and goes to that server only; another
address needs the key typed again, and a key of an older version, kept without a server, is not sent anywhere. It is never sent
over `http://` unless the server is on your network (an address of the local network, `localhost`, a name without a dot or
ending in `.local`, `.lan`, `.home.arpa`, `.internal`). Redirects are not followed. The passwords file is read again only
when it changed. An Icecast or SHOUTcast answer that is still open after 8 KiB is refused as garbled, and detecting the kind
of a server takes 8 seconds at most. The radio runs the same `ffmpeg` as the sharing on the network (`PATH`, the usual
places, or beside the program; an empty or relative entry of `PATH` is skipped).

## Checked against real servers

On 18 December 2026, against Icecast 2.4.4 (the libretime/icecast container) with the requests the application sends:
`PUT /mount` with `Expect: 100-continue` is answered `HTTP/1.1 100 Continue`; a second source on the same mount gets
`403 Forbidden` with the body `Mountpoint in use`; a wrong password gets `401 Authentication Required`; the older
`SOURCE` method is answered `200 OK`; `/admin/metadata?mount=…&mode=updinfo&song=…` with the source user's credentials
is answered `200`. The AzuraCast station list was compared with the public demo's `GET /api/stations`: `frontend`,
`mounts[].path`, `format`, `bitrate` and `is_default` are where the parser reads them. SHOUTcast 2 was tried on 19
December 2026 with DNAS 2.6.1.777 for Linux: it takes the legacy source on the listener port plus 1, shows the name, the
genre, the site and the title, and players read the stream at 128 and 320 kbit/s. The same server refuses or cuts an MP3
stream that starts with an ID3 tag or a Xing header ("Unable to sync to the stream"), which is why OpenStentor writes
neither. SHOUTcast 1 has not been tried against a real DNAS yet.

Tried on 19 December 2026 with an AzuraCast in a container on the same computer, its API key and a DJ account, with the sound
of the demo and without the page: the station was read and turned into a destination by the code of the application, with the DJ
mount point `/` of a default installation, then `/live`. Both times AzuraCast showed a live DJ and the show name, a listener
heard the sound in MP3 at 128 kbit/s, and the station went back to its own songs after the stop. The same through the page, with
a real console, is check E49-20.

The same day, in the same way: the station was restarted while on air, the application said "The server closed the connection.
Trying again in 2 s" within a tenth of a second and was live again 2.5 s after the cut; the application was ended while on air, no
`ffmpeg` stayed and the station was free; a wrong password was told as "Refused: wrong password"; the password was in no command
line, and in no file of the settings folder but `streaming-secrets.json`.
