# Security policy

## Report a problem in private

Please do not open a public issue for a security problem.

Use GitHub's private report: go to the
[Security tab](https://github.com/BaptGosse/OpenStentor/security/advisories/new) of this repository and choose
"Report a vulnerability". Only the maintainer sees it. Say what you found, how to reproduce it, which version and
system you used, and what an attacker gains. Do not attach a show, a console export or a log that holds
credentials: describe where they are instead.

You will get an answer as soon as it can be given, and a say in when the problem is made public. A fix is released
before the details are. OpenStentor is a small project run by one person, and it has no bug bounty.

## Which versions

Only the latest release gets fixes.

## What matters here

These are the parts where a mistake costs the most. A report about any of them is welcome.

- **The local API.** Every control of the console goes through a socket in your runtime folder, with mode 0600 and
  a check of the user id of each connecting process. Any program running as you can control the console: that is
  the purpose. A way for another user, a web page or the network to reach it is a vulnerability.
- **WebSocket and OSC.** Both are off by default and listen on `127.0.0.1`. The WebSocket needs a token stored in a
  file only you can read, and refuses a web page whose origin is not local or listed. OSC has no authentication:
  it is for a trusted network, and the documentation says so. A way to run a shell command, a raw write or a file
  access through them is a vulnerability: commands only ever come from the bindings in your own preferences file.
- **The freeze guard.** On Linux a small program runs as root, started by udev for each RØDE console. It only
  reads the console's control interface and throws the data away. Its service has no capability, no network, one
  read-only device and a closed system call list. A way to make it open another device, write, read what the
  console sends or gain a power is a vulnerability. So is its udev rule matching a device that is not a console.
- **Passwords in shows.** A show is the full state of the console, which can hold the Wi-Fi key, network names,
  account and call credentials, serial numbers and paired devices. They are blanked when a show is saved unless
  the user asks otherwise (`--include-credentials`), and a diagnostics report holds none. A credential that
  reaches a saved show, a backup, a log, an error message, a screenshot or a report by mistake is a vulnerability.
- **Files that others give you.** Shows (`.osshow` is a zip file), boards and sounds can come from someone else.
  A file that crashes the application, writes outside its folder, or makes it write something dangerous to the
  console is a vulnerability.
- **The packages.** The repositories are signed with a key of the project; the fingerprint is in
  [docs/install.md](docs/install.md#repositories). Releases carry checksums and a build provenance attestation.
  A package that installs more than what the page says, or a way to make a user trust another key, is a
  vulnerability.

## Not in scope

- A problem in the console's own firmware: report it to RØDE.
- An attack that needs the attacker to be root, or to be already running as you with full access to your files.
- An OSC port that you opened to an untrusted network on purpose.
- Findings from an automatic scanner with no demonstration of an effect.

## What we do not collect

OpenStentor has no telemetry and contacts a server only when you ask it to look for a new version (one request to `openstentor.baptgosse.eu`). See [Privacy](README.md#privacy).
