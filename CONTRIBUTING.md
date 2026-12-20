# Contributing

Thank you for helping. You do not have to write code: a test on your own console, a bug report with a
diagnostics report, a translation or a fixed sentence in the docs all count. Everyone follows the
[code of conduct](CODE_OF_CONDUCT.md). Everything in the repository is written in English.

## Before you start

- A bug or a missing function: look at the [issues](https://github.com/BaptGosse/OpenStentor/issues) first.
  The big pieces of work are the issues labelled `epic`; [ROADMAP.md](ROADMAP.md) says which come next.
- For a large change, open an issue or a discussion before you write it, so that nobody works twice.
- A security problem goes through [SECURITY.md](SECURITY.md), never through a public issue.

## The code

| Folder | What it holds |
|--------|---------------|
| `crates/protocol` | values, trees, sync messages and USB HID framing; no input or output |
| `crates/device` | console model, live session, transports, the simulated console, shows and restore, the freeze guard program |
| `crates/computer` | the computer side: applications, PipeWire graph, combined sources, rules |
| `crates/ui` | the Slint files and the code generated from them, nothing else |
| `app` | application logic, the bridge between console and interface, command line, local API |
| `docs` | installation, automation, design, and `docs/protocol` for what is known about the console |
| `docs/tests` | the test book: every check, one file per epic |
| `site` | the website and the test results page (SvelteKit, built with bun) |
| `packaging` | rpm, deb, Arch, AppImage, Flatpak, Nix, Windows and macOS installers, the package repositories |

## Build

You need Rust 1.92 or later, plus the fontconfig and xkbcommon development files
(Fedora: `sudo dnf install cargo rust fontconfig-devel libxkbcommon-devel`;
Debian and Ubuntu: `sudo apt install cargo libfontconfig1-dev libxkbcommon-dev`).

**Mind your memory.** The interface crate is large. One `cargo check -j 1 -p openstentor` on GitHub's runner
(December 2026) peaked at 7.2 GB of memory for one compiler process and took 3 minutes 21, and the runner needed
extra swap to build it. A release build (fat LTO, one codegen unit) takes a few minutes and several gigabytes. Plan
for more than 7 GB of free memory, and if your computer starts to swap or freezes:

- use `cargo check -p openstentor` while you work on logic: the interface is compiled apart, so a change that
  does not touch it is quick;
- limit the parallel jobs, for example `cargo build -j 2`;
- build with `--profile fast` (no link-time optimisation) instead of `--release`;
- build one crate at a time, and close your browser.

```sh
cargo run -p openstentor -- --demo          # try it without a console
cargo build --profile fast -p openstentor   # a quicker build to use
just install-user                           # put that build in ~/.local
```

## Try it without a console

`--demo` replaces the console with a simulated one that speaks the real protocol (`--demo duo` simulates a
RØDECaster Duo). In demo mode the data, cache, config and state folders are a `demo` subfolder, so your real
shows, backups and settings are never read or changed. Useful options:

```sh
openstentor --demo --page pads              # open a page: console, channels, pads, mixes, settings, recordings, shows, computer, about
openstentor --demo --advanced               # advanced mode, whatever the saved choice
openstentor --demo --page console --size 1280x800 --screenshot /tmp/console.png
```

The simulator is the first place to build and test anything. A feature that only works on a real console is
not finished, and a feature that only works on the simulator is not proven.

## Test

```sh
just check      # format, clippy with warnings as errors, then every test
just lint       # formatting and clippy only
just test       # cargo test --workspace --all-targets --locked
just deny       # licences, advisories, duplicate dependencies (needs cargo-deny)
```

Every test runs on GitHub for each pull request; a full campaign, the one the site shows, is started by hand. Every new behaviour comes with:

- unit tests next to the code, and integration tests against the simulated console in `tests/`;
- lines in the test book, `docs/tests/NN-name.md`, in the format of [docs/tests/README.md](docs/tests/README.md)
  (`Id | Kind | Check | Expected | Result`, the result always "to run"). In `site/`, `bun install --frozen-lockfile &&
  bun run book` names any mistake in the books.

**Tests on a real console** are the most useful help there is. Take a line of kind `hardware` in the test book, do
it, and copy `docs/tests/results/hardware/_template.yaml` to `DATE-NAME.yaml` with the model, the firmware and
the result of each line. Never write a serial number, a network name or a password in it. Do the lines marked
**care** only when you understand the undo that goes with them.

## Anything that writes to a console

The console does not tell us what a write did, and a wrong write can cut the sound of a live show or leave the
console in a state that only a restart cures. So:

- Never write a property whose effect is not established. Writing `mixLevelWithAnchor` on a physical channel cut
  the sound on a real console: it is refused, and stays refused.
- Record what you know in `docs/protocol/values.md`, with how it is known (confirmed, decoded, likely, unknown). A
  value that is not established is never shown as certain.
- The console does not echo a write: apply it locally in the session as well.
- Anything that opens a source, raises a level or opens the speakers asks the user first, and a restore says what it
  will change before it changes it.
- A behaviour that has only run against the simulator stays behind a switch in Settings, "Under test", off by
  default. It leaves that list when a hardware line of the test book has passed.
- Transfer mode must always end, after an error, a cancel or a crash. Never leave the console without a reader on
  its control interface: that is what the freeze guard is for ([docs/architecture/freeze-guard.md](docs/architecture/freeze-guard.md)).
- Never open `/dev/hidraw*` or the console's storage from a test, a script or an example. Use the simulator.
- Decoding never panics on unexpected data. A credential, serial number or network name never reaches a log, a
  fixture, an error message, an exported show or a screenshot unless the user asked for it.
- Nothing is committed that was captured from a real console without being cleaned: use `tools/sanitize_state.py`.

## Commits and pull requests

- One change per commit. The subject is in the imperative, under 72 characters ("Refuse a show from another
  model"), with a body if the reason is not obvious. Add `Refs #N` as the last line for the issue it belongs to.
- Run `just check` before you push, and `cargo fmt --all`. GitHub then runs every test on your pull request, on Linux,
  Windows and macOS: nothing to start.
- Fill in the pull request form: what changed, how you tested it, and whether a console was involved.
- A new dependency needs a reason: popular, maintained, a licence that `deny.toml` allows, default features off
  when possible.
- Code has no narrative comments: short documentation comments on items, and names that explain themselves. No
  `unwrap`, `expect` or `panic` outside tests, and `unsafe` is denied.

## Words and design

- Every visible text goes through `@tr`, and every control has an accessible label. Texts follow the rules of
  "Words" in [docs/design.md](docs/design.md): name things as printed on the console, a button says what
  happens, an error says what happened and what to do.
- The design rules are in [docs/design.md](docs/design.md). The first one: legible, then beautiful. No text under
  13 px, readable contrast, nothing truncated, a state never told by colour alone, and a page judged at 100 % and
  at 125 % interface scale and at 900 by 600.
- Do not copy RØDE's artwork, text or code. Say "RØDECaster" only to say what OpenStentor works with.

## Translations

The website is being translated into nine languages, and so is the application: English, French, German, Dutch,
Italian, Spanish, Simplified Chinese, Russian and Danish. One file per language holds every text of the
application, and `just translations` keeps them in step with the code. The guide for translators is
[docs/translating-app.md](docs/translating-app.md). A native speaker who reads a translation is worth more
than a new language.

## Licence of your contribution

What you contribute is under the [Mozilla Public License 2.0](LICENSE), like the rest, and you keep your rights on
it. Only send what you wrote yourself or have the right to share, and never code or text copied from the maker's
software. The name and the logo stay reserved: [TRADEMARKS.md](TRADEMARKS.md).
