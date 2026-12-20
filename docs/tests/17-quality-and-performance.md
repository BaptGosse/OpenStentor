# Epic 17: Quality and performance

Issue #17. Code: `fuzz/`, `crates/protocol/tests/robustness.rs`, `.github/workflows/fuzz.yml`.

## Fuzzing of the decoder

Everything the console sends goes through `crates/protocol`. A console, a cable fault or a hostile USB device can send
any bytes: the decoder must never panic, loop forever or allocate without bound.

Four targets live in `fuzz/fuzz_targets/` (cargo-fuzz, libFuzzer, nightly toolchain):

| Target | What it feeds |
|--------|---------------|
| `decode` | raw bytes to `sync::decode`, then checks that encoding and decoding again gives the same bytes |
| `reports` | the bytes cut into 64-byte and 256-byte reports to the reassembler and `name_reply`, then `decode` on what comes out |
| `apply` | the bytes decoded, then applied several times to a small fixed tree and to an empty mirror |
| `value` | raw bytes to the value, string, compressed integer and tree readers |

Run one locally, from the repository root (needs `cargo install cargo-fuzz --locked`):

```sh
cd fuzz
cargo +nightly fuzz run decode -- -max_total_time=60
```

The seed corpus is in `fuzz/corpus/<target>/`, made of messages already present in the unit tests. A crash is written
to `fuzz/artifacts/<target>/`; replay it with `cargo +nightly fuzz run decode artifacts/decode/crash-…`, then add the
exact bytes as a unit test in `crates/protocol` with the fix. The Fuzz workflow on GitHub runs every target (inputs:
seconds per target) by hand and every Monday, and keeps the crashes as an artifact.

`crates/protocol/tests/robustness.rs` is the always-on net: a few thousand random and mutated messages through the same
entry points on every `cargo test`, with a fixed seed so a failure repeats.

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E17-01 | unit | `cargo test -p openstentor-protocol --test robustness` | all pass, under a second in release and a few seconds in debug | to run |
| E17-02 | static | `cd fuzz && cargo +nightly fuzz build` | the four targets build | to run |
| E17-03 | static | `cd fuzz && cargo +nightly fuzz run decode -- -max_total_time=300` | no crash, no timeout, no out-of-memory | to run |
| E17-04 | static | `cd fuzz && cargo +nightly fuzz run reports -- -max_total_time=300` | no crash, no timeout, no out-of-memory | to run |
| E17-05 | static | `cd fuzz && cargo +nightly fuzz run apply -- -max_total_time=300` | no crash, no timeout, no out-of-memory | to run |
| E17-06 | static | `cd fuzz && cargo +nightly fuzz run value -- -max_total_time=300` | no crash, no timeout, no out-of-memory | to run |
| E17-07 | static | start the Fuzz workflow by hand on GitHub with 60 seconds per target | the job succeeds and uploads no `fuzz-crashes` artifact | to run |

## Memory and processor

Measured with `/proc/<pid>/smaps_rollup` (proportional set size, PSS) and the processor time of the process over
30 seconds, the window open on the Console page. In demo mode on a display without a graphics card, 0.6.0 used
123 MB (52 MB of its own) and 32 % of one core on 18 December 2026: the simulated console moves its meters all
the time and everything is drawn by the processor, so that is not an idle figure. Measured the same way on
20 December 2026, 0.8.0 used 120 MB (55 MB of its own) and 32 %.

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E17-08 | hardware | OpenStentor on Fedora x86-64, a RØDECaster Pro II connected and silent, the window open on the Console page for several minutes: PSS and processor time over 30 s | under 100 MB, close to 0 % of a processor | to run |
| E17-09 | static | `file` and `readelf -S` on `target/release/openstentor` after `cargo build --release` | "stripped", no `.symtab` and no `.strtab` section; the file is about 55 MB smaller | to run |

## Size of the generated interface code

The interface is turned into Rust at build time, and its size drives the memory and the time of the build. Each
step of the `ui/lean` branch is measured on the generated `app.rs` (bytes and item trees, counted as
`ItemTreeVTable_static ! (static VT`). A change of the interface code that must change nothing is proved by the
accessibility tree and the Tab order of every page (`app/tests/all/ui_tree.rs`), dumped on the base commit and on the
branch by the Interface identity workflow (started by hand), and by the screenshots of the Integration workflow.
Once the reference of the base commit exists, commit it as `app/tests/snapshots/ui_tree.txt` so that the test also
runs in the campaign.

| Id | Kind | Check | Expected | Result |
|----|------|-------|----------|--------|
| E17-10 | static | `ocslint`, then count the item trees of `app.rs`: base 109,622,206 bytes and 2505 item trees | after the steps of `ui/lean`: 83,883,025 bytes and 1598 item trees without `dev-pages` | to run |
| E17-11 | e2e | Interface identity workflow on `ui/lean` | the two dumps are identical (`cmp` succeeds) | to run |
| E17-12 | e2e | Integration workflow before and after: the pictures of every page and theme, compared pixel by pixel | no different pixel apart from the meters and the clock | to run |
| E17-13 | unit | `cargo test -p openstentor --test all ui_tree::` | passes (compares with `app/tests/snapshots/ui_tree.txt` once it exists) | to run |
| E17-14 | e2e | `openstentor --demo --page gallery` built without the `dev-pages` feature | stops with "the gallery is not in this build"; with `--features dev-pages` the gallery opens | to run |
