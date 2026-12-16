# Getting help

OpenStentor is a free project run by one person. Help comes from the documentation, from other users and from
the maintainer when time allows. There is no paid support and no promised answer time.

## Start here

| You want to | Go to |
|-------------|-------|
| Install it, or fix an install | [docs/install.md](docs/install.md) |
| Make the console stop freezing | [Freeze protection](docs/install.md#freeze-protection) |
| Know what works on your system | [docs/platforms.md](docs/platforms.md) and [what works today](README.md#what-works-today) |
| Script the console | [docs/automation.md](docs/automation.md) |
| Use the console on Linux without OpenStentor, or load pads and copy recordings | the [guides](https://openstentor.baptgosse.eu) on the website |
| Look around without a console | `openstentor --demo` |

## Ask a question

Use the [Discussions](https://github.com/BaptGosse/OpenStentor/discussions). Search first: the answer may be
there. Say your system, your console model and its firmware version, and how it is connected.

## Report a bug

[Open an issue](https://github.com/BaptGosse/OpenStentor/issues/new/choose) and choose "Bug report". The form asks
for what the maintainer needs to understand it: the console model and firmware, your system, the USB mode and
the diagnostics report (Settings, Diagnostics, then "Copy diagnostics"). The report holds no password, name or
serial number, and you can read it before you copy it.

**Never attach a show, a backup or an export of the console to an issue.** They can hold your Wi-Fi password and
account credentials, and an issue is public.

If the console has frozen, restart it first, then check that the freeze guard is active (`openstentor info`).

## Security

A security problem is reported in private: [SECURITY.md](SECURITY.md).

## Help us help you

If you own a RØDECaster Pro II or a Duo, running the checks of the [test book](docs/tests/README.md) on your
console is the best help there is: see [CONTRIBUTING.md](CONTRIBUTING.md).
