# Visual identities, Russian and first-factory practice

Development follow-up to ABSENCE 0.3.0, 2026-11-30. English remains the default. No campaign save format, recipe, economic or observation rule changes.

## What players can use

Settings is available on the title screen and in the Escape menu. Language, theme, notifications and independent 75–200% UI zoom persist in `$XDG_CONFIG_HOME/absence/settings.json`. Existing zoom/favorite/notification settings migrate. The latest user request explicitly permits localized interfaces, superseding the original English-only release requirement.

| Theme | Presentation |
| --- | --- |
| Signal Foundry (default) | Original twelve-cell industrial sprites, mineral clusters, warm copper highlights and world-tinted geology |
| Paper Universe | Ivory paper, dark ink, contour hatching and vector machinery |
| Classic Signal | Original dark observatory palette and fine geometric icons |

Art is code-native. Sprite material runs become snapped rectangles in the physical framebuffer. Text stays at its final physical raster size in every theme; no low-resolution canvas, enlarged text texture or sharpening filter is involved. Visible tiles remain culled. Theme changes do not change a world's contents or how it simulates.

English and Russian cover menus, resources, machines, recipes, research, commissions, descriptions, guide, notifications and tutorial. The Russian catalog has **665 entries**. The bundled 89,624-byte Absence Mono subset covers every character in that catalog, including Cyrillic. The OFL license and renamed family are retained. Identifiers and player-authored data stay unchanged in saves. Building search accepts English and localized names. OS/JSON parser diagnostics may retain their original technical text; CLI diagnostics/documentation remain English.

## Separate practice mode

Learn to Play is available on the title screen and in the Escape menu, or through `--tutorial`. Eight lessons teach:

1. Observation stops the selected world's time; camera controls and the practice boundary.
2. Place an Extractor on marked Ferrite.
3. Connect a right-facing Conveyor, Furnace and Storage.
4. Build a Generator and actually load Carbon into its input.
5. Observe another world and produce five Alloy through the ordinary simulation.
6. Return to Origin and collect from Storage through its real inspector.
7. Discover Electronics with actual cargo and industrial-production requirements.
8. Return to the previous campaign/title, with pointers to Circuits, Portals and the guide.

Next requires the actual lesson result. A text acknowledgement cannot complete a construction/production task. Practice starts from normal cargo and uses validated player commands, not Lab cheats. Restart resets the game and private lesson evidence. A held campaign, its camera and editing state return on exit. Practice cannot autosave into a campaign slot; Lab entry is blocked until practice ends. Stock, time, research and library edits never transfer automatically. Explicit file exports remain ordinary player actions.

## Verification performed

- Formatting, strict locked Clippy, release build and **83 tests pass**. New checks cover catalog uniqueness/parameter retention, all dynamic templates, machine/recipe/tutorial translations, preference migration and the complete ordinary-command lesson path. Existing conservation, migration, replayability, statistics, Lab and presentation checks remain green.
- First Signal still produces Origin 93 / Foundry 78 Alloy, five Circuits and 82 deliveries with identical save continuation. Engineering strategies A/B/C pass. Thermal/temporal scenario D remains deferred.
- **140 renderer frames**: 31 screens each for Foundry English, Foundry Russian, Paper Russian and Classic Russian, plus all eight tutorial stages in both languages. Frames use the actual 1920×1200 framebuffer on the physical 150% display. Title, factory, language/theme settings, guide, research, representative engineering panels and tutorial stages were visually reviewed. Long translations are wrapped/measured before rendering. Renderer checks wrote no player saves or preferences.
- Real keyboard/pointer checks in a disposable nested Hyprland selected Russian and all three themes, loaded fuel through the inspector, completed every lesson, restarted practice and returned to the held campaign. Serialized campaign digests matched exactly before/after. Choices survived an actual process restart. A separate native title-screen pass opened Settings, changed language, verified covered controls stayed blocked, entered/exited practice and quit cleanly. No campaign slot was created by temporary diagnostic practice.
- The display runner repeated all **eight windowed/fullscreen combinations at 100%, 125%, 150%, 200%**, native pointer hitboxes, six independent UI scales and both ends of both scrollbars. Fullscreen remained 1920×1200 throughout. A short-click miss discovered in the first scrollbar run was fixed by also honoring the pressed edge; the complete repeat passed.
- User Hyprland/Omarchy configuration was untouched. Only disposable test processes/configuration were created and removed. An earlier unrelated test-compositor startup failure was traced to its launch environment, not to a game or desktop configuration change.

Screenshots are unmodified renderer exports, not concept art:

- [Signal Foundry, Russian](images/experience-foundry-ru.png)
- [Theme and language settings](images/experience-settings-ru.png)
- [Paper Universe](images/experience-paper-ru.png)
- [Guided practice](images/experience-practice-ru.png)
- [Title and first steps](images/experience-title.png)

## Measured cost

Same local machine and method as HIDPI.md: Intel i5-1335U, native Wayland, physical 1920×1200 at 150%, three-second settle then five-second CPU sample, isolated XDG paths, one game at a time. Percentages refer to one logical core. These are short samples, not sustained FPS or all-driver guarantees. RSS/peak varied between repeated native launches; the full observed range is disclosed rather than attributing a single high sample to a language.

| Measurement | Samples after this update |
| --- | --- |
| Small universe, Foundry English | 95,252–111,428 KiB RSS; 7.0–7.2% idle CPU |
| Small universe, Foundry Russian | 95,572–111,624 KiB RSS; 7.4–8.0% idle CPU |
| Small universe, Paper English | 94,624 KiB RSS; 6.6% idle CPU |
| Small universe, Classic English | 94,740 KiB RSS; 6.4% idle CPU |
| Four-world Foundry overview | 99,012–111,328 KiB RSS; 6.4–6.6% idle CPU |
| Largest sampled process peak | 119,832 KiB (117.0 MiB) |
| Stripped binary | 2,499,120 bytes (previous HiDPI binary: 2,297,120) |
| Font | 89,624 bytes (previous Latin subset: 77,748) |
| 4,096 Conveyors / 2,000 ticks | 0.110 s; 0.055 ms/tick; conservation passed |
| 1,519 mixed structures / 217 grids / 2,000 ticks | 0.530 s; 0.265 ms/tick; zero topology rebuilds |

Small-universe observed RSS stayed below the earlier 110 MiB target, but transient peaks exceeded it. New art/localization increases rendering footprint; no speedup is claimed. Pixel sprites batch contiguous material cells; font fitting measures nominal/chosen sizes instead of rasterizing every intermediate size. The existing idle throttle and simulation accumulator remain unchanged. There is no new ordinary-play render target or graphics dependency. Long-session font-cache growth across many DPI/zoom transitions and other drivers remain unmeasured.

## Reproduce

```bash
./scripts/cargo fmt --check
./scripts/cargo clippy --all-targets --locked -- -D warnings
./scripts/cargo test --locked
./scripts/cargo build --release --locked
./target/release/absence --verify-scenario
./target/release/absence --verify-engineering
./target/release/absence --render-check "$PWD/artifacts/experience/ru" --language ru --theme foundry
./target/release/absence --render-check "$PWD/artifacts/experience/practice" --language ru --tutorial
python3 scripts/profile-native.py target/release/absence --play --theme foundry --language ru
./play.sh --tutorial --language ru
```

For native clicks, use `python3 scripts/check-experience.py ENVIRONMENT.json` followed by `python3 scripts/check-display.py ENVIRONMENT.json`. Both require the disposable `/tmp/abs-dpi-*` compositor and `ABSENCE-TEST` output described in [HIDPI.md](HIDPI.md#reproduce), and the optional bundled virtual-pointer helper. They refuse the user desktop runtime and isolate game data/settings. The native transcript and screenshots are in ignored `artifacts/visual-update/interactive`; display evidence is in `artifacts/hidpi/matrix`. A context JSON from a stopped fixture must not be reused as a live environment.

Human testing of enjoyment, tutorial clarity for absolute beginners, and translation feedback is still needed. The automated walkthrough verifies reachability and isolation, not player enjoyment or broader language coverage. This update ships English and Russian; other translations are future work.
