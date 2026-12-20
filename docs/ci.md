# Continuous integration

The interface crate (`crates/ui`) is generated Rust: about 110 MB, 1.1 million lines, 8 to 20 GB of memory to compile. A free GitHub Linux runner has 16 GB (14 GB or 10 GB of swap are added), Windows and macOS runners have less. Compiling that crate is nearly all of the cost of every workflow, so the rule is: **compile it as few times as possible per workflow.**

Timings below are orders of magnitude, not measurements (nothing was compiled or run when this page was written). "Before" comes from the comments in the workflows (the first build of the application without a cache takes most of an hour); "after" is what the changes should give. Check them on the first runs and correct this page.

## Why the interface is compiled several times

Cargo reuses a build only when profile, features, flags and compilation mode match.

- `openstentor` has `openstentor-ui` with the feature `test-ids` as a dev-dependency. Any command that builds tests or `--all-targets` compiles the interface with that feature (and Slint debug information); a command that does not (`cargo check -p openstentor`, a release build, the demo build) compiles it a second time without it.
- `check` and `clippy` are different builds for the workspace crates, the interface included.
- A different profile (`dev`, `fast`, `release`) is a different build.
- `Swatinem/rust-cache` removes the workspace crates from the saved `target`, so the interface was never restored from the cache: only third-party dependencies were. Every run recompiled the interface at least once per job. The next section is the answer to this.

## The interface, compiled once and cached by content

Composite actions `.github/actions/interface-cache` (restore) and `interface-cache-save` keep the compiled output of `openstentor-ui` in an `actions/cache` entry of its own:

- **Key**: system, architecture, kind (`build` or `clippy`), profile folder, variant (feature set, for example `test-ids-llvm`, `demo-llvm`, `plain-llvm`), hash of `rustc -vV`, hash of the `RUSTFLAGS`, and the hash of `crates/ui/**`, `translations/**`, `Cargo.lock` and `Cargo.toml`. Any `.slint` file, the build script, a dependency bump or a new compiler gives a new entry; a commit that only touches `app/`, `crates/device` and so on gives the same key.
- **Content**: `target/<profile>/deps/libopenstentor_ui-*`, `.fingerprint/openstentor-ui-*` and `build/openstentor-ui-*` (the build script and the 110 MB of generated Rust that its output points to).
- **Freshness**: cargo rebuilds a crate whose sources are newer than what it built, and a checkout dates every file from now. After the restore, the sources of the interface and the translations are dated 2000-01-01 and the restored files now, which is newer than the third-party dependencies restored by rust-cache and older than nothing that matters. `CARGO_INCREMENTAL=0` everywhere. If anything is off (dependencies rebuilt, other flags), cargo simply recompiles: the cache can only cost time, never correctness.
- **Writing**: only the jobs that build the interface save it, on `integration` and `main` (a release saves its own), and only when the key did not exist.

Within one run, the interface is compiled by one job per variant and the others receive its product: the Linux test programs are built once in `build-linux` and the other Linux job only downloads the archive; the demo job has a variant of its own (another feature set). A variant that nobody changed is restored in a minute, in every run.

Size: a few hundred MB per entry, about eight entries (Linux tests, demo, clippy in `static` and in `integration`, Windows, macOS, release tests, `fast`). Entries unused for seven days are evicted. If the 10 GB budget becomes tight, drop the `fast` and the macOS entries first.

## The Linux build: mold, one test program

- **One integration test program for the application.** The 34 files of `app/tests` are modules of `app/tests/all/main.rs`: the interface is linked once instead of 34 times. 475 `#[test]` before and 475 after. In nextest and in the reports a test is `all::console_page::<name>` (binary `openstentor::all`, test `console_page::<name>`). The commands of the test book read `cargo test -p openstentor --test all console_page::<name>`; the filter is a substring, so `computer_page::` also selects the tests of `pad_computer_page::`. Everything that changes the language shares one lock (`process_lock::LANGUAGE`), since all the modules now live in one process under `cargo test` (under nextest each test has its own process, as before).
- **mold** (`apt install mold`, `-C link-arg=-fuse-ld=mold`) for the Linux test and demo builds and the release test job. Release builds, Windows and macOS keep the default linker.
- **Cranelift and the nightly compiler: tried on 20 December 2026, dropped.** With `-Zthreads=8` one process took 15.4 GB on a machine of 16 GB: the build took 18 minutes when all went well, more than 48 another time, and lost its machine with LLVM beside it. The normal compiler needs 17.7 GB at the peak, builds the test programs in 11 minutes and runs the 1737 tests in 3 (two jobs; one job: 17.3 GB and 15 minutes). Cranelift also lacks `pmulhu`, an instruction that the number writer of `serde_json` uses: 80 tests aborted. Every test now runs on the compiler of the releases.
- **The interface compiled once.** `crates/ui/build.rs` writes files that Cargo watches. They were newer than the start of the script, so that each command compiled the interface again (19 minutes for `cargo nextest archive` after `cargo test --no-run`): the script now dates them in the past.

## Measures

`integration` (clippy) and the Linux release build run with `--timings` and upload `cargo-timing.html` (`timings-integration`, `timings-linux-<arch>`); `build-linux` writes its memory to the log every 20 seconds. `.github/scripts/timed.sh` wraps them in `/usr/bin/time -v` and writes the duration and the peak memory (of the whole build, which the interface dominates) to the step summary.

## Expected times (to confirm on the first runs)

| Job | Before | After, interface changed | After, interface unchanged |
| --- | --- | --- | --- |
| Linux unit tests | 1 build of the interface and 34 links, about 50 to 70 min | `build-linux` about 20 to 30 min then 5 to 10 min of tests | about 5 min of build, 5 to 10 min of tests |
| Demo | about 50 min | about 20 to 30 min | a few minutes |
| Static | 1 clippy of the interface | unchanged | clippy replays the interface from its cache: minutes |
| Windows and macOS unit | about 1 h | about 1 h (LLVM, one link) | the interface restored: 20 to 30 min |
| Integration | 1 clippy | unchanged | minutes |
| Release | no test | + one Linux test run in parallel with the builds | same |

## First run: what to watch

- `build-linux`: the summary line (duration, peak memory); `Compiling openstentor-ui` must be absent from the log of a second run without a change in `crates/ui`, and `interface-cache` must say "The interface comes from the cache". If it still compiles, read the `.fingerprint` of the interface (`-v` build log "Dirty openstentor-ui: ...") to see which time or flag cargo disliked.
- `unit-linux`: 475 tests in `openstentor::all` plus the engine and the interface binaries; the junit file joins the engine's and the application's as before.

## integration.yml (push on `integration` and `design`)

Compiles the pages gathered on the branch and keeps the application as an artifact. No test runs.

| Step | Before | After |
| --- | --- | --- |
| Check engine, `--all-targets` | one compile of the three light crates | removed (covered by clippy) |
| Check application | interface without `test-ids` | removed (covered by clippy) |
| Check tests | interface with `test-ids` | removed (covered by clippy) |
| Clippy, whole workspace, `--all-targets`, `-j 1` | a third interface compile | the only check: one interface compile with `test-ids` |
| Build, profile `fast`, only with `[build]` in the commit message | release-like interface compile | unchanged (another profile, cannot be shared) |
| Pictures in demo mode | unchanged | unchanged |

Expected: 3 interface compiles (check app, check tests, clippy) become 1 for the checks, so the compile job goes from roughly 3 compiles plus a build to 1 plus a build. The step that was `check-app.txt` and `check-tests.txt` is now part of `check-clippy.txt`; the step fails on a compile error like the checks did, and lints stay informational (no `-D warnings` here).

Cache: key `integration`, saved only from `integration` and `design` (a branch cannot read another branch's caches, so `design` needs its own).

## tests.yml (a campaign started by hand, and every pull request)

A pull request to `main` that touches the code, the site, the packages or the test book runs the same jobs, the coverage
threshold included. It stores nothing: no cache, no result on the site. A newer push to it cancels its older run. The
pull request of a release (`release/*`) is left out, since its content already passed the campaign and the rehearsal.
A campaign is one at a time and is never cancelled by a pull request.

### Static checks

`site/campaign/static.ts` runs the commands of the test book that use a known tool. Before, clippy ran four times (`--workspace --all-targets --locked -- -D warnings`, the same without `--locked`, `-p openstentor -p openstentor-device`, `-p openstentor-device -p openstentor`, `-p openstentor-computer`), each one linking the interface again in the worst case.

Now every plain clippy command is answered by **one** workspace clippy with `-D warnings` and JSON messages. A command is clean when no warning or error comes from the packages it selects or from the workspace crates they depend on (read from `cargo metadata`), which is what clippy reports for `-p`. A command with any other flag is still run on its own. The report keeps one run per command, with the same names and the same `static.json` format. Differences to know:

- commands without `-D warnings` used to fail only on an error; they now fail on any warning in their packages, which is what the test book says ("no warning");
- the duration of each derived run is that of the shared clippy.

`cargo +1.92 check -p openstentor-protocol -p openstentor-device --locked` is kept: it does not build the interface.

Expected: 4 clippy runs (3 to 4 interface compiles) become 1. Cache key `tests-static`.

### Unit tests, per system

This section describes the first rework; the Linux part is superseded by the section on the Linux build above (`build-linux`, `engine`, `unit-linux`).

1. `cargo nextest archive` builds the test programs once and stores them in `tests.tar.zst` (Linux: `openstentor` and `openstentor-ui`; Windows and macOS: the whole workspace).
2. `cargo nextest run --archive-file` runs them. On Linux the engine (protocol, device, computer, i18n) is run first under `cargo llvm-cov nextest`, as before, so the interface is never instrumented.

Before, Linux built the interface in a plain `nextest run` and the other systems in `nextest run --workspace`; the gain on one machine is small (a build is a build) and mostly makes the build time and the test time visible separately in the log. The archive is the base for splitting the run: if the tests ever last long, add a build job that uploads the archive and a matrix of `--partition count:N/M` jobs that download it, so no partition compiles anything. It is not done now because the tests are short compared to the build, and each extra runner costs a start and a download. Cache keys `tests-unit-linux`, `-macos`, `-windows`.

The coverage rule, the page file on Windows, the junit gathering and the report artifacts are unchanged.

### Demo mode (e2e)

Builds `cargo build -p openstentor` in the `dev` profile without `test-ids`: its own interface compile (the one that cannot be shared with the test build, since the interface has a different feature set). It could use `--features openstentor-ui/test-ids` to share the compile with the unit job on Linux (same profile, same flags, same cache key), at the price of testing a binary that carries ids and Slint debug information. Not done: the product under test stays the shipped one. Cache key `tests-e2e`.

### Caches

One `rust-cache` per kind of job with a stable `shared-key`, saved (`save-if`) only on `integration` and `main`; a manual run on another branch reads the caches and does not write. This keeps the 10 GB budget for the three Linux/macOS/Windows test caches, the static cache and the e2e cache instead of one cache per branch and per `Cargo.lock` hash.

## builds.yml, release.yml, fuzz.yml

Unchanged. They build release artifacts (`--release` or `--profile fast`), which share nothing with the checks, and already use `shared-key` with `save-if: false` for the check jobs. `fuzz.yml` does not compile the interface.

## sccache

Not enabled. Reasons:

- third-party dependencies are already restored by `rust-cache`; sccache would store them a second time and eat the 10 GB budget;
- the interface is the expensive part. sccache can cache a non-incremental library (`CARGO_INCREMENTAL=0` is set), and could hit on a commit that does not touch any `.slint` file, but the build script that generates the Rust still runs, the interface changes in most commits, and the objects are large, so most runs would miss and the cache would churn;
- it does not apply to link steps.

If you want to try it: `mozilla-actions/sccache-action` pinned by SHA (find it with `gh api repos/mozilla-actions/sccache-action/tags`), `SCCACHE_GHA_ENABLED=true`, `RUSTC_WRAPPER=sccache` on the `unit` Linux job only, and compare the interface compile time on a commit that changes only `app/`.

## What to watch on the first run

- integration: the clippy step must show the same crates compiled once (look for a second `Compiling openstentor-ui` in the log: there should be one); `check-clippy.txt` replaces the three check files.
- tests, static: `static.json` must contain the same commands as before, and a clippy command must show the same duration for every package.
- tests, unit: `nextest run --archive-file ... --workspace-remap .` must find `target/nextest/ci/junit.xml`; the first run has no cache, the second must restore the dependencies.
- cache: after two runs, `gh cache list` should show one entry per key.
