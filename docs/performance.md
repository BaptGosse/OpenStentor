# Performance and weight

Measured on 2026-12-19 on the 0.7.0 integration build (`fast` profile: release without LTO) and on the published 0.5.0 Linux x86-64 package (`release` profile). The application was run in demo mode on a hidden Wayland session (mutter, headless), so the renderer is the software one (shared-memory buffers) and no real console is attached. Numbers about processor time are therefore an upper bound for the drawing, and say nothing about the OpenGL path.

## What was measured

| | 0.5.0 package | 0.7.0 `fast` build |
|---|---|---|
| File size | 165 MB (not stripped) | 187 MB (not stripped) |
| Same file after `strip` | 110 MB | about 116 MB |
| `.text` (code) | 77 MB | 76 MB |
| `.rodata` | 10 MB | 11.6 MB |
| `.eh_frame` (unwinding tables) | 7.2 MB | 9 MB |
| `.rela.dyn` (PIE relocations) | 4.7 MB | 6 MB |
| `.symtab` + `.strtab` | 52 MB | 71 MB |
| Start to first buffer shown | 0.41 s | 0.42 to 0.51 s (two runs) |
| PSS at rest (30 s, 60 s) | 118 MB | 121 MB, 124 to 130 MB |
| Threads | 22 | 21 |
| Processor, demo, window drawn at 50 images per second | 29 % of a core | 31 to 32 % of a core |

The 0.7.0 `fast` build has no LTO, so its code size is not what the release package will have; the 0.7.0 package will be measured when it exists.

### Where the weight is

- The binary is 70 % generated interface. By symbol size, `openstentor_ui` is 35 MB of 101 MB of named symbols, and the Slint types instantiated for it (`core`, `alloc`) another 15 MB. The compiler generates one Rust type and one `new`, `item_geometry`, `drop`, `ensure_updated` and `window_adapter` per element: 2 400 component instances for 9 500 lines of Slint, 7.9 MB for the `new` functions alone. The Gallery and Design pages are 1.1 MB of it (about 1 %).
- `i_slint_core` is 8 MB, the application 4 MB, `zbus` and `zvariant` 2 MB, device protocol 0.9 MB. Fonts: one 455 kB file (Radio Canada). Pictures: only SVG, rendered at run time. Translations: 6.3 MB of sources in the repository, about 1 MB compiled.
- Everything else (winit, accesskit, rustls, zip, clap, ksni, jpeg and webp decoders of the SVG renderer) is under 0.5 MB each.
- 55 MB of every package was symbol tables. `strip = "symbols"` was set, but Cargo drops it for a package that has its own `[profile.release.package.*]` entry, and `openstentor` and `openstentor-ui` both have one (a hello-world with the same layout reproduces it). Fixed in `Cargo.toml` (see below).

### Memory (0.7.0, PSS 124 MB at rest)

| Part | PSS |
|---|---|
| The executable's own pages | 47 MB |
| Heap | 20 MB |
| Anonymous memory | 20 MB |
| Graphics drivers loaded by the machine (Nvidia, LLVM, Mesa) | about 31 MB |

About 70 MB belongs to the program: the pages of its code and the Slint component tree, so a smaller executable lowers resident memory. The drivers depend on the machine and are not ours.

### Wake-ups

- The device thread polls: `pump` waits 10 ms, then the loop looks at the command queue and the timers, so it wakes 100 times a second even when nothing moves (1 000 `clock_nanosleep` calls in 10 s under `strace`). With the simulator this is a sleep; with the real console it is a read with a 10 ms timeout.
- In demo mode the window is redrawn 50 times a second because the simulated meters move. 22 % of a core is the main thread (software drawing), 3 % the `gl0` thread, 2 % the `gdrv0` thread, 1 % the others. A silent real console must be measured on hardware (test E17-08).
- 5 threads are named `openstentor`, 3 `traceq`, 4 `sh_opt`: the thread count (21) is not a problem, but the unnamed ones cannot be told apart in a profiler.

## Done on this branch

| Change | Effect | Risk |
|---|---|---|
| `strip = "symbols"` repeated in the two package overrides of the release profile | Executable 55 MB smaller on disk in the tarball, deb, AppImage, Alpine and Arch builds (rpm strips its own). Nothing is loaded from the symbol tables, so no change in memory or speed. Checked on a hello-world with the same override layout: `not stripped` before, `stripped` after. | None. A panic message still prints; only symbolised native backtraces are lost, as they were meant to be. |

### The lighter interface code changes no picture

On 19 December 2026 the 166 pictures of the Integration workflow (every page, both themes, 1280 and 900 pixels wide, Simple and
Advanced) were compared pixel by pixel between the build before `ui/lean` was merged (ac0746a) and the one after (13bd0b5d). 131
are the same, or differ only by the meters of the top bar. The other 35 differ by live levels, the hour of a show, the blinking
cursor of the search field, the features added in between on Computer and Broadcast, and one by a defect older than the merge:
the board of the pads was sometimes too high in a small window. What the pictures do not show, the names for a screen reader and
the order of the Tab key, is for the Interface identity workflow, not run yet.

`cargo deny check` stays green, `cargo check -p openstentor-device --all-targets` passes. No dependency was changed: the audit found nothing that is both unused and safe to remove.

## Dependency audit

- Every direct dependency is used (checked by reading imports).
- Slint is already reduced: default features off, the renderers femtovg and software, winit, accessibility. No Skia, no Qt, no linuxkms, no system tray feature (the application uses `ksni` itself). The software renderer is kept as the fallback of machines without OpenGL. Wayland and X11 support are both kept in `backend-winit`: dropping X11 would break X11 sessions.
- `image` with JPEG and PNG comes from `i-slint-core`; GIF and WebP decoders come from `resvg`'s `raster-images`, enabled by `i-slint-common`. Neither can be switched off from our side.
- Duplicates come from Slint, winit and `ureq`, not from our own manifests: `rustix` 0.38 and 1, `thiserror` 1 and 2, `tiny-skia` 0.11 and 0.12, `smol_str`, `hashbrown` (four versions), `getrandom` (three), `miniz_oxide` (two), `percent-encoding`. The only one under our control is `base64` 0.22 (ours) against 0.23 (`ureq`, `usvg`): about 30 kB, and 0.23 changes the decoder's strictness, so left alone.
- `ureq` with `rustls` and `ring` is the only TLS stack. There is no async runtime beyond `async-io`, used by `zbus` and `ksni`.

## Proposals, by gain over risk

1. **`opt-level = "s"` for `openstentor-ui`: tried on 19 December 2026, not adopted.** Two builds of nearly the same code (13bd0b5d as usual, b11e2c5d for size), three runs of each in turn on the same computer, in demo on a hidden display: the file goes from 102.2 to 91.1 MB (`.text` 68.3 to 56.3 MB), but the memory at rest does not go down (PSS 132.0 and 133.7 MB, medians), the first picture takes 1.68 s with both, the processor 30.5 and 30.7 % of a core, and the build of the application takes 33 minutes instead of 26. The pages of code in memory are those that run, and they stay about the same. The lighter interface code of `ui/lean` made the file smaller too (116.3 to 102.2 MB) and left the memory where it was (131.7 and 132.0 MB).
2. **Let the device thread sleep until something happens.** Replace the 10 ms poll by a wait on the device descriptor and the command channel (`poll` on the hidraw file and an eventfd, or a read timeout of 50 to 100 ms with a wake-up channel for commands). From 100 wake-ups a second to a handful at rest, which is the main lever for battery and "close to 0 %". Risk: medium, the transfer and freeze-guard code depends on this loop's timing; needs the hardware tests.
3. **Redraw only what changes.** Check on hardware that a silent console produces no frames (meters at rest must not request an image). If they do, stop the meter animation timers when the level is unchanged. Gain: the processor time at rest. Risk: low, visible only if a meter fails to fall back to zero.
4. **Drop the Gallery and Design pages from the release build** behind a Cargo feature of `openstentor-ui` (1.1 MB, 1 % of the code). Low gain, and the pages are used in the screenshots of the test campaign: keep them unless the size matters elsewhere.
5. **Fewer components generated.** The Slint compiler inlines each component use into its own Rust type. Sharing `if` and `for` bodies and replacing near-identical pages by one component with properties lowers the 2 400 instances. Real gain (the `new` functions alone are 7.9 MB), real risk and work on the interface: only as part of a redesign.
6. **Compressed relocations** (`-z pack-relative-relocs`) would save 6 MB of `.rela.dyn` and some start-up work, but needs glibc 2.36: not possible on Ubuntu 22.04 (the build runner) or Debian 11. Not recommended.
7. **`panic = "abort"`**: about 10 % of the code and the 9 MB of unwinding tables, but the transfer code must take the console out of transfer mode after a panic. Excluded.
8. **Fat LTO** was tried and ran out of memory on the build machines. Another option: LTO only for the non-interface crates; the gain is on `i_slint_core` and the application (12 MB of code), perhaps 5 to 8 %.

## How to measure again

Demo mode on a hidden session: `ocdemo BINARY`, with the same `smaps_rollup` and `/proc/PID/stat` reads as above; start-up is the time from the process start to the first `wl_surface.attach` of a buffer in `WAYLAND_DEBUG=1`; wake-ups with `strace -c -f -p PID`.
