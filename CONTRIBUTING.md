# Contributing

## Layout

- `crates/protocol`: values, trees, sync messages and HID framing; no I/O.
- `crates/device`: console model, live session, transports, simulator. No user interface.
- `crates/ui`: Slint files and the code generated from them, nothing else.
- `app`: application logic, the bridge between console and interface, command line.
- `docs/protocol`: what is known about the console, with the certainty of each fact.
- `docs/tests`: the test book.

## Rules

- A value whose meaning is not established is never presented as certain. Record how it is known
  in `docs/protocol/values.md`.
- The console does not echo our writes: apply them locally, and never write a property whose
  effect on the hardware is unknown without the user asking for it.
- Decoding never panics on unexpected data. Credentials never reach a log, a fixture or an
  exported show unless the user asks for it.
- Every new behaviour comes with tests against the simulated console and lines in the test book.
- All visible text goes through `@tr` and every control has an accessible label.
- Code is self-explanatory: short documentation comments on items, no narration.
- Commits: imperative subject under 72 characters, with `Refs #N` for the epic.

## Building fast

Interface code is compiled separately from application code. Use `cargo check -p opencaster`
while working on logic, and `cargo run -p opencaster -- --demo` to try it without a console.

## Licence of contributions

What you contribute is under the Mozilla Public License 2.0, like the rest. You keep your rights on it.
Only send what you wrote yourself or have the right to share, and never code copied from the maker's
software.
