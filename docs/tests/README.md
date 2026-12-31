# Test book

Every change adds its checks here while it is written. The campaign is run later, in one go, then
each line gets its result. Nothing is marked as passed without having been run.

One file per epic, named after its issue number: `docs/tests/03-design-system.md`. Its title is the
name of the epic: `# Epic 3: Design system`.

## Line format

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E03-01 | unit | `cargo test -p openstentor prefs` | all pass | to run |

Kinds:

- **static**: formatting, clippy, licences, advisories, spelling, packaging linters;
- **unit**: tests next to the code and in `tests/`, against the simulated console;
- **e2e**: the real application driven in demo mode, screenshots included;
- **hardware**: a manipulation on a real console, with what must be seen or heard. Say how to
  undo it, and flag with **care** anything that cuts sound, writes to storage or restarts the
  console.

Identifiers are `E`, the number of the epic, then the number of the line. They are never reused. A
literal pipe inside a cell is written `\|`. The Result column always says `to run`: results come from
reports, and the [test page](https://openstentor.baptgosse.eu/tests/) puts them next to the
lines. `bun run book` in `site/` checks the files and names the line of each mistake.

## How a result reaches a line

A line passes when at least one run matches it and every run that matches passed. One failure fails
it. If a test it names did not run, or was skipped, it stays "not run yet".

| Kind | What ties a run to the line |
|------|-----------------------------|
| unit | A `cargo test` or `cargo nextest run` command, with `-p`, `--lib`, `--bin`, `--test`, `--exact` and filters, read as cargo does. Without a command, a test name such as `session::reconnects`, where `*` stands for anything. When a line names several, each one must have run. |
| static | The command itself, when the cell holds nothing but commands. |
| e2e | The scenario that lists the line in `proves`, in `site/campaign/scenarios.json`. List a line only if the assertions of the scenario cover everything it expects; a screenshot that nobody looked at proves nothing. |
| hardware | A session file, see below. |

A static line with words around its command, such as "once the screenshots are published", cannot be
proved by the command alone. It stays "not run yet" until a report names it in `proves`.

## Hardware sessions

Copy [results/hardware/_template.yaml](results/hardware/_template.yaml) to
`results/hardware/DATE-NAME.yaml`, fill it in during the session and commit it. The most recent
result of each line counts. A failed line needs a note. Never write a serial number, a network name
or a password in it.

## Campaign order

1. static: `just lint`, `just deny`
2. unit: `just test`
3. e2e in demo mode
4. hardware, read-only checks first, then writes, then storage

The Tests workflow, started by hand, runs the first three on GitHub. It adds one file per campaign and
its screenshots to the `test-results` branch, which keeps the history after the artifacts expire,
then the site is published again. A pull request runs the same jobs without keeping their results.
