# The freeze guard

Why it exists and how to check it: [docs/install.md](../install.md#freeze-protection). This page says what it
rests on, with the lines of the Linux source (master, December 2026), and what happens at each moment. Linux is
under the GPL, version 2; the excerpts are short and quoted only to explain.

## What the kernel does

Opening is enough. The first reader starts the polling of the interface, the last one stops it
(`drivers/hid/hidraw.c`, `hidraw_open` and `drop_ref`):

```c
if (!dev->open++) {
        err = hid_hw_power(dev->hid, PM_HINT_FULLON);
        ...
        err = hid_hw_open(dev->hid);
```
```c
if (!hidraw->open) {
        ...
                /* close device for last reader */
                hid_hw_close(hidraw->hid);
```

`hid_hw_open` submits the input request (`usbhid_open`, `hid_start_in`), and `hid_irq_in` submits it again after
each report, without asking whether anyone read it (`drivers/hid/usbhid/hid-core.c`):

```c
status = usb_submit_urb(urb, GFP_ATOMIC);
```

Each reader has its own list. A reader that is slow, or stopped, loses its own reports and holds back nobody
(`hidraw_report_event`):

```c
list_for_each_entry(list, &dev->list, node) {
        int new_head = (list->head + 1) & (HIDRAW_BUFFER_SIZE - 1);

        if (hidraw_is_revoked(list) || new_head == list->tail)
                continue;
```

A read fails with `EIO` only once the device is gone (`hidraw_read`): that is how the guard knows it is over.

```c
if (!list->hidraw->exist) {
        ret = -EIO;
```

## Moment by moment

| Moment | What reads the console | Risk |
|--------|------------------------|------|
| Plugged in, before the guard starts | nothing | none: the console only reports changes to a program that opened a session, and OpenStentor waits for the guard |
| Plugged in again without losing power, after a session | nothing until the guard starts | if the firmware keeps the session, a change waits until the guard reads. To try on a console |
| OpenStentor opens, closes, crashes | the guard | none: the interface never loses its last reader |
| USB mode change, console restart | the node goes away, the guard ends, another starts for the new node | as for plugging in. `BindsTo` the device makes systemd stop the old one first, even when the number of the node is the same |
| The computer sleeps | nothing, with the guard as with the kernel parameter: `hid_suspend` stops the requests | `hid_resume` starts them again because the interface is still open. A console unplugged meanwhile gets a new guard |
| The guard dies | nothing for about 0.3 s, then systemd starts it again | a change made in between waits. OpenStentor keeps the console open up to three seconds longer if it is closed at that moment |
| Update of the package | the old guard goes on | none: no package restarts it, and neither do needrestart (deb) and NixOS |
| Removal of the package | the guard goes on until the console is unplugged | none |
| `systemctl stop` by hand | nothing | the console freezes at the next change if a session was opened |
| The computer stops | the guard, until systemd ends the last programs | as for any reader: after that, the bus stops |

What a blocked console does when a reader comes back is not known: USB lets the pending report through, and the
firmware should then go on.

## How the application knows

Looking at the open files of other programs does not work: the guard belongs to root. Instead the guard locks
`/run/openstentor-guard/hidrawN/console` and writes in it the name the kernel gave this plug, for example
`0003:19F7:0094.000D`, whose last number goes up at each plug. The application tries to take the lock: refused
means that the guard lives. Then it compares the name with that of the node it is about to open. A file left
behind, the guard of another console or that of a previous plug never count.

## Choices

- **A second program, not a sub-command.** `openstentor` loads the interface, fonts and graphics libraries: too much
  for a service that runs as root from the start of the computer. `openstentor-guard` is a binary of the
  `openstentor-device` crate, with nothing but the standard library at run time.
- **Root without its powers, not `DynamicUser`.** The node belongs to root and only the user at the screen is given
  access. Systemd could open it for an unprivileged guard (`StandardInput=file:`), but on Fedora SELinux does not
  let systemd itself read a hidraw node (`init_t` on `usb_device_t`), which also rules out its file descriptor
  store. The guard therefore opens the node itself, as its owner, without any capability.
- **The interface number, not a list of ids.** The rule takes interface 9 of any RØDE device, and interface 3 of a
  RØDECaster for the second port. The guard then reads the report descriptor in `/sys`, and does not open a device
  that is not a console.
