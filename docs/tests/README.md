# Test book

Every change adds its checks here while it is written. The campaign is run later, in one go, then
each line gets its result. Nothing is marked as passed without having been run.

One file per epic, named after its issue number: `docs/tests/03-design-system.md`.

## Line format

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E03-01 | unit | `cargo test -p opencaster prefs` | all pass | to run |

Kinds:

- **static**: formatting, clippy, licences, advisories, spelling, packaging linters;
- **unit**: tests next to the code and in `tests/`, against the simulated console;
- **e2e**: the real application driven in demo mode, screenshots included;
- **hardware**: a manipulation on a real console, with what must be seen or heard. Say how to
  undo it, and flag with **care** anything that cuts sound, writes to storage or restarts the
  console.

## Campaign order

1. static: `just lint`, `just deny`
2. unit: `just test`
3. e2e in demo mode
4. hardware, read-only checks first, then writes, then storage
