# Native Wayland HiDPI correction

Implemented and verified locally on 2026-11-30, branch `codex/wayland-hidpi`. No Hyprland/Omarchy configuration, host output scale, global dependency or background service was changed. Simulation and save format remain unchanged.

## Actual cause

The old startup explicitly set `high_dpi: false`. On the real eDP-1 display, protocol tracing recorded a logical 1280×800 fullscreen surface at 150% display scaling with buffer scale one. The application rendered the small buffer and the compositor enlarged it onto 1920×1200 pixels. Text was also rasterized at design font sizes before the fixed 1440×900 camera transformed it, introducing another sampling mismatch.

Miniquad 0.4.11's Wayland backend only understood integer output scale and cast DPI to integers during resize. Turning on its HiDPI flag alone would not provide exact fractional native buffers. Its output-scale callback also treated output announcements globally rather than tracking the outputs entered by this surface.

The previous `--render-check` used a fixed 1440×900 target, so those exports did not prove what the native window/compositor displayed. This check now uses the current physical framebuffer dimensions.

## Fix

- Enable HiDPI and vendor a pinned source patch of Miniquad 0.4.11, retaining its original licenses. There are no global Cargo-cache edits or new runtime packages. [Patch details](../vendor/miniquad/PATCHES.md) identify the changes.
- Negotiate `wp_fractional_scale_v1` with a surface viewport. Preferred scale is divided by 120; the EGL buffer is `round(logical_size × scale)`. Buffer scale remains one and viewport destination is the unscaled surface size, as required by the [protocol](https://gitlab.freedesktop.org/wayland/wayland-protocols/-/blob/main/staging/fractional-scale/fractional-scale-v1.xml).
- Keep exact logical dimensions separately from framebuffer pixels. The new backend `window::logical_size()` preserves odd logical sizes rather than attempting to reconstruct them by dividing rounded pixels. `screen_size()` is physical. Integer fallback uses the maximum scale of outputs actually entered by the surface.
- Resize EGL and emit resize/pointer updates on DPI changes even without a new toplevel size. Retain surface-local cursor position; pointer-enter, motion and button coordinates agree. Window resizing and fullscreen restoration share this path.
- Use one aspect-preserving viewport for design coordinates, independent UI zoom, bounded scrolling and inverse mouse mapping. Logical mouse input passes through DPI into framebuffer coordinates before inversion. Different aspect ratios letterbox rather than stretch.
- Measure and draw fonts with identical raster parameters. Raster size follows the final physical camera scale; camera compensation makes one glyph atlas texel cover one framebuffer pixel. Text baselines, axis-aligned strokes and rectangle edges snap to pixels. Curves use physical-radius-dependent tessellation. Joined box outlines keep one geometry submission.
- Production draws directly into the native framebuffer. No sharpening filter, low-resolution framebuffer enlargement, forced nearest-neighbor font sampling or compositor workaround is used.

## UI scaling

Menu → Settings offers **75%, 100%, 125%, 150%, 175%, 200%**. `--ui-scale N` accepts any integer from 75 through 200. This is full interface zoom, including text, geometry and hitboxes; it never changes buffer resolution. Preferences retain an alias for old `text_scale` settings.

`Ctrl` + `-`/`+` changes zoom; `Ctrl+0` restores fitted layout and centers scrolling. At enlarged zoom the canvas is scrollable: drag the edge scrollbars or middle-drag. All canvas edges remain reachable, including controls outside the initially visible region. This is explicit canvas scrolling, not responsive panel reflow or a silent reduction of requested zoom.

`F11` toggles fullscreen. `./play.sh --windowed` starts a resizable window. UI and raster transforms refresh every frame using current framebuffer/DPI values. The launcher watches vendored source as well as application source.

## Real display and mode/scale tests

Hardware: Intel Core i5-1335U, real 1920×1200 panel, logical 1280×800, Hyprland 0.56.2 / Wayland at **150%**. The fixed client's protocol trace contains `preferred_scale(180)`, viewport destination **1280×800**, and Mesa `create_immed(..., 1920, 1200, ...)` buffers. Native-size exports and actual presented-window screenshots were visually inspected. The [settled real-display screenshot](images/hidpi-presented-150.png) was captured after the compositor opening animation; the client was native Wayland, fullscreen, at logical 1280×800 and physical 1920×1200.

A second, disposable Hyprland instance used its own temporary configuration/runtime and an independent headless output. Its monitor changes did not address the host display. The same live game window was resized, switched modes and changed DPI. Exact logical geometry and physical buffer dimensions were asserted against compositor client geometry:

| Display scale | Windowed logical size | Windowed physical buffer | Fullscreen logical size | Fullscreen physical buffer |
| --- | --- | --- | --- | --- |
| 100% | 1001×701 | 1001×701 | 1920×1200 | 1920×1200 |
| 125% | 1001×701 | 1251×876 | 1536×960 | 1920×1200 |
| 150% | 1001×701 | 1502×1052 | 1280×800 | 1920×1200 |
| 200% | 1001×701 | 2002×1402 | 960×600 | 1920×1200 |

All eight cases passed, including returning from fullscreen to the previous window dimensions. The odd window sizes intentionally test fractional rounding; at 200% this test window can extend beyond the output, while its buffer still matches its actual surface dimensions.

The compositor pointer was moved into a known map hitbox at every scale. Actual virtual-pointer clicks selected the intended Furnace at 200% display scaling. All six UI zoom presets retained a **1920×1200** framebuffer. Real scrollbar clicks at 200% UI zoom reached both ends of both axes; `Ctrl+0` restored a fitted, unscrolled interface. Sixteen mode/zoom/scroll snapshots and coordinate JSON files were recorded in ignored `artifacts/hidpi/matrix`.

An initial headless-only test compositor could not initialize a render backend; the successful fixture used nested Wayland plus its separate headless output. Only the disposable test process failed. It was diagnosed from its own logs/core metadata; the running user desktop was unaffected. The successful compositor and its temporary runtime were stopped/removed after verification.

## Automated and visual checks

- **77 tests pass**: all 75 existing simulation/save/gameplay checks plus two presentation property tests. The latter sweep DPI 1/1.25/1.5/2, six UI scales, four framebuffer sizes (including 3840×2160 and 800×600), pointer inversion, native glyph scaling, snapped edges and scroll bounds.
- Format checking, strict locked Clippy and release build pass without warnings.
- Original First Signal and engineering strategies A/B/C pass unchanged, including save continuation. The existing deferred Temporal scenario remains deferred.
- The actual renderer exports **31 screens at 1920×1200** on the real 150% display. Title, factory, settings and representative engineering panels were inspected. No player saves/settings were written by renderer checks; native profiling and automated interaction use isolated XDG directories.
- Screenshots are actual game renders/presented surfaces: [native factory](images/hidpi-native-150.png), [settings](images/hidpi-settings.png), [enlarged interface](images/hidpi-ui-200.png). They are not concept art or sharpened images.

## Performance

Same local profiling method: three-second settle, five-second CPU sample, temporary save/settings directories. Idle CPU is a percentage of one logical core. These short samples are not a sustained-FPS or all-hardware guarantee.

| Measurement | Previous 0.3.0 low-DPI rendering | Fixed native rendering |
| --- | --- | --- |
| Small-universe RSS / peak | 93,508 KiB / 91.3 MiB | 93,972 KiB / 91.8 MiB |
| Four-world demo RSS / peak | 94,536 KiB / 92.3 MiB | 94,628 KiB / 92.4 MiB |
| Small-universe idle CPU | 4.6% | 6.2% |
| Four-world overview idle CPU | 6.0% | 6.2% |
| Release binary | 2,220,864 bytes | 2,297,120 bytes |
| Conveyor workload median / tick | 0.109 s / 0.0545 ms | 0.107 s / 0.0535 ms |

Current conveyor samples: 0.112/0.107/0.104 seconds for 2,000 ticks and 4,096 Conveyors; conservation passes. Mixed 1,519-structure/four-world/217-grid workload: 0.521 seconds, about 0.260 ms/tick, zero topology rebuilds. Simulation code/economics did not change and these timings do not establish a speedup.

Idle rendering now draws 2.25 times as many actual application pixels on this display, so the small CPU increase is disclosed. RAM increases about 0.45 MiB for the small universe; the binary grows about 3.4%. There is no additional full-screen offscreen pass during ordinary play. The existing idle throttle and deterministic 10 TPS scheduler remain.

## Reproduce

```bash
./scripts/cargo fmt --check
./scripts/cargo clippy --all-targets --locked -- -D warnings
./scripts/cargo test --locked
./scripts/cargo build --release --locked
./target/release/absence --verify-scenario
./target/release/absence --verify-engineering
./target/release/absence --render-check "$PWD/artifacts/hidpi/native"
python3 scripts/profile-native.py
./play.sh --windowed --ui-scale 125
```

`--display-check DIRECTORY` opens a temporary demonstration and writes live coordinate/framebuffer diagnostics. The matrix runner `python3 scripts/check-display.py ENVIRONMENT.json` requires a separately launched disposable Hyprland, a `/tmp/abs-dpi-*` runtime and a headless output named `ABSENCE-TEST`. Its JSON contains only `XDG_RUNTIME_DIR`, `WAYLAND_DISPLAY` and that instance's `HYPRLAND_INSTANCE_SIGNATURE`; it rejects the ordinary user runtime. The runner isolates game saves/preferences, uses wtype/grim/hyprctl and reaps its game process. It explicitly scopes monitor commands to that test instance.

Optional real-click automation builds locally from the bundled protocol/test source, using existing Wayland development tools; these are not game build/runtime dependencies:

```bash
mkdir -p artifacts/hidpi
wayland-scanner client-header tests/protocols/wlr-virtual-pointer.xml artifacts/hidpi/pointer-protocol.h
wayland-scanner private-code tests/protocols/wlr-virtual-pointer.xml artifacts/hidpi/pointer-protocol.c
cc -O2 -Wall -Wextra -I artifacts/hidpi tests/display-click.c artifacts/hidpi/pointer-protocol.c -lwayland-client -o artifacts/hidpi/click
```

Only one physical monitor/GPU was visually tested. Other resolutions are covered by coordinate tests; live fractional changes and two virtual outputs were exercised in the isolated compositor. Other drivers, X11 visual quality and long sessions remain unmeasured. The design canvas intentionally preserves the existing visual layout; enlarged zoom scrolls rather than automatically reflowing panels.

The subsequent [experience update](EXPERIENCE.md) adds themes, English/Russian and guided practice. Its current suite has 83 passing tests. The full display matrix and real pointer/scrollbar checks were repeated successfully after the UI changes. Scrollbar navigation now also honors the pressed edge when a short click begins and ends between rendered frames.
