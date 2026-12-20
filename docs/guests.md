# Remote guests

RØDE's CallMe lets a guest join from a browser link through RØDE's cloud, with the console registered on RØDE's portal. OpenStentor does not
reproduce that. It offers the same experience with open tools, from the **Guests** tab of the Broadcast page and from the command line.
Status: written, not yet run (see tests E12-83 to E12-93).

## Invite a guest

"Invite a guest" makes a room on [VDO.Ninja](https://vdo.ninja/), a free and open source service, with a name of 20 characters drawn from the
operating system's random source (32 letters and digits, about 100 bits). It then:

1. shows the **guest link**, with Copy;
2. opens the **host link** in the default browser.

The same from a terminal:

```
openstentor guest invite             # prints the guest link, then yours, and opens yours
openstentor guest invite --no-open   # only prints them
openstentor --json guest invite --no-open   # {"room": "...", "guest": "...", "host": "..."}
```

No QR code is made: the application has no QR dependency. Paste the link into a message.

### The links

| Link | Parameters |
|------|------------|
| guest | `?room=ROOM&audioonly&novideo` |
| host | `?director=ROOM&showdirector&audioonly&novideo` |

Whoever knows the room name can open the director's page first and be the director: the guest link carries that name, so
send it only to the guest. A password on the room (`&password=`) exists in VDO.Ninja, but its documentation read for this
review does not say that the director link takes it, so the links carry none; the room name (100 random bits) is the only
protection.

All of them are documented by VDO.Ninja at <https://docs.vdo.ninja/>: `room` (the room name, see "Rooms"), `director` (the director's page of a
room, see "Director"), `showdirector` (the director also takes part in the room, see "Rooms"), `audioonly` (send sound without a camera,
see the Icecast and audio guides) and `novideo` (do not play video, see the video parameters). Nothing else is added. The room name is
percent-encoded.

## Send the browser to the console

Once the host link is open and its microphone is allowed, the browser appears in the Guests tab. "Use for the call" does two things, only for
that application:

- it plays on the console's **Chat** channel, so the guest is heard on the console like any other voice;
- it listens to the console's **USB 1 chat** return, which is a mix-minus: everything except the guest, so the guest hears everyone but themselves.

Both are remembered as rules of the Broadcast page (so a new window of the same browser follows) until "Stop", which removes them and puts
back what they replaced. If several browsers have sound, the tab asks which one holds the link. No other application is moved. Routing needs
the console in dynamic multitrack mode, like the rest of the page.

## Your own call application

"Call them with your own application" lists every application with sound: Discord, Zoom, Jitsi, or a phone connected through Bluetooth. It does only the routing
above; the call stays in that application.

## Privacy

- The call goes from browser to browser. VDO.Ninja's servers help the two browsers find each other (signalling) and may relay sound when a direct path
  is not possible.
- The room name is the only secret. Anyone with the guest link can join; share it only with the guest. "New room" makes another name.
- RØDE's CallMe, RØDE's cloud and any registration are not used.
