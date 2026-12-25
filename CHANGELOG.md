# Changelog

## Unreleased

## 0.10.0 - 2026-12-25

### Added

- Added a **Fullscreen** switch (`fullscreen` / `--fullscreen`, default
  `off`) and **1440p** (`2560×1440`) and **4K** (`3840×2160`) window size
  choices in **Picture → Display**; older `resolution = fullscreen` files
  and `--resolution fullscreen` flags continue to turn fullscreen on
  ([#3](https://github.com/akitaonrails/rea-screamer-trilogy/issues/3)).

### Fixed

- Linux (`screamer-play` and the AppImage): playing with **Fullscreen** off
  now skips `gamescope -f` and opens a resizable desktop window at the
  chosen **Display** size even when `gamescope` is installed on the host
  ([#3](https://github.com/akitaonrails/rea-screamer-trilogy/issues/3)).

## 0.9.3 - 2026-12-06

### Fixed

- Screamer 2 showed a black screen for a second and closed, with
  `dosbox ended: exit code: 0` in `launcher.log` (rea-screamer-trilogy#2,
  Windows 10, 0.9.2, Polish CD). The log shows the game was found in a
  CD's `3DFX` folder. Such a folder holds Milestone's 3dfx program
  (`S2_3DFX.EXE`) but not the installed game (no `DATA` folder, no
  `DOS4GW.EXE`), and the game quits as soon as DOSBox starts it
  (reproduced with 0.9.2 under Wine: the program quit after 0.4 s). Play
  and `--check` now refuse such a folder, say what it lacks, and ask for
  the folder the game is installed to.
- The DOSBox program is chosen more strictly: `dosbox =` (or
  `SCREAMER_DOSBOX`) when set, else the bundled dosbox-staging beside the
  launcher, else a dosbox-staging on `PATH`. The launcher no longer looks
  for a DOSBox near the game folder (GOG installs ship DOSBox 0.74 in
  `DOSBOX\`), passes over any DOSBox that is not dosbox-staging, refuses a
  `dosbox =` that names a missing file or another DOSBox (it used to fall
  back silently), and warns when it is dosbox-staging without the
  launcher's hooks. `launcher.log` and `--check` name the program and what
  it is (`dosbox ... (the launcher's dosbox-staging, beside the launcher)`).

## 0.9.2 - 2026-11-21

### Fixed

- Windows CI: link `synchronization` alongside `ntdll`/`userenv`/`bcrypt` in
  `patches/dosbox-staging-screamer-hooks.patch` for Rust std's
  `WakeByAddressSingle`/`WakeByAddressAll`.

## 0.9.1 - 2026-11-21

### Changed

- Replaced placeholder launcher icon with custom high-contrast 256×256 Screamer Trilogy supercar artwork for Windows executable and Linux AppImage shortcuts.

## 0.9.0 - 2026-11-09

- Fix: Screamer and Screamer Rally asked for their CD although its image
  was in the game folder (a player's report on Quiver, Windows, 0.8.2).
  The launcher looked for the image in a few fixed folders only, and
  started DOSBox with an empty CD drive when it found none there. It now
  also searches every folder directly inside the game folder (`CD`, `ISO`,
  any name), accepts a bare `.bin`/`.img` CloneCD rip when there is no cue
  sheet, skips a cue sheet whose image is missing (DOSBox could not mount
  it), and says when no image was found: under the game folder in the
  window ("No CD image found for Screamer Rally: it will ask for its
  CD."), and with where it looked and why in `--check` and
  `launcher.log`, instead of "directory mount fallback".

- Fix (Windows): a game folder whose path has letters outside plain ASCII
  (`D:\Jogos Ação\Screamer`) could not be mounted: DOSBox opens host paths
  through the ANSI code page (under Wine it even ended at `IMGMOUNT`). The
  launcher now hands DOSBox Windows' short (8.3) name for such a path, and
  warns in `launcher.log` when the drive keeps no short names.
- README, Known limitations: the games keep their own resolutions
  (Screamer: 640×480 or 320×200 in 256 colours); the launcher's shaders
  and the 3dfx builds' doubled resolution are what it can add.
- Updated rea-launcher-sdk to v0.5.0, for its Windows short-path helper
  (below). The unknown-edition form no longer says a SHA-256 alone is
  enough (issue #1: a build that needs a byte fix needs the file read),
  and asks for the file's size.

## 0.8.4 - 2026-11-07

- Updated rea-launcher-sdk to v0.4.4. The AppImage's portable Wine fix in
  that release does not affect Screamer's native Linux build; the launcher
  stays on the current SDK.

## 0.8.3 - 2026-11-07

- README: Screamer (1995) has no 3dfx build of its own. The community "3DFX Voodoo 3 Patch" needs a real Voodoo 3, not the Voodoo 1 DOSBox emulates, so a folder patched that way is refused like any build the launcher does not know. Nothing changes in the launcher itself.

## 0.8.2 - 2026-11-05

- Windows: `ScreamerLauncher.exe` now says what it is: its name, version, publisher and icon show in Explorer's Properties, and it carries a standard Windows manifest. Antivirus programs are less likely to flag it as an unknown program.
- Updated rea-launcher-sdk to v0.4.3.

## 0.8.1 - 2026-11-03

From a Windows 10 test of 0.8.0 by an outside tester (rea-launcher-sdk#1):

- Updated rea-launcher-sdk to v0.4.2.
- Windows: a double click on `ScreamerLauncher.exe` no longer opens a black console window beside the settings window. `--help`, `--check` and `--controllers` still print to the terminal you start them from (and `--check > report.txt` works); from a shortcut, with no terminal, they show their text in a message box. DOSBox starts without a console window of its own.
- Closing the settings window without pressing Play exits 0 (it was 3). `--settings`, which `screamer-play` uses, still exits 3.
- `--check` while the launcher's window is open now says "The Screamer Trilogy launcher window is open. Use it there, or close it and try again." and exits 5, as across the rea launchers; while a game runs it says so and exits 5. Before, it ran alongside.
- README: what to do when Windows SmartScreen says "Windows protected your PC" (the launcher is unsigned: More info, then Run anyway), and that the launcher writes nothing to the registry.

## 0.8.0 - 2026-11-03

- Updated rea-launcher-sdk to v0.4.1.
- New `look` option: `look = original`, `enhanced` or `steam_deck` in `launcher.cfg`, or `--look` for one run, sets every picture option at once, like the look cards in the window. Picture options set after it still win. The window saves the look you pick, and the first run saves the recommended one. On Linux, `screamer-play` sizes gamescope from the look (Steam Deck 1280×800, the others 1920×1080) unless `resolution` says otherwise.
- Linux: when the launcher stops on an error before the game starts (no game folder, a build it doesn't know, the game already running), it now shows the message in a window with a button to the matching issue form, also when started from `screamer-play`. Before, a double-clicked AppImage just closed and the message only reached `launcher.log`.
- Linux: a second `ScreamerLauncher` started directly (from a menu or the AppImage, not through `screamer-play`) is refused while the first one is open, instead of opening a second window.
- Windows: a second start brings the open settings window forward through the SDK's lookup (a visible window of this launcher's own program). If DOSBox is still running from an earlier launcher that was ended, Play is refused instead of copying files under the running game.
- Starting the launcher while it or its game is already running now exits with code 5, as across the rea launchers (it was 2; `screamer-play --play` returned 0). `--help` lists it.
- Window: with the gamepad off, each disabled row says why once, right under it: "Turn on Gamepad above to change the deadzone." (and the rumble). In the Buttons tab the layout cards say "Turn on Gamepad in the Controls tab first." in place of their notes; the red line above them is gone.
- Linux: the settings window reads every connected pad, not only the first one, and Back (View) also goes back.
- Bug report form: a "What worked?" checklist (window, game start, a full race, gamepad, sound and CD music, Alt+Tab, each way of quitting).

## 0.7.0 - 2026-11-02

- CI: the Windows zip's `ScreamerLauncher.exe`, DOSBox and DLLs are import-checked (`sdk/packaging/check-imports.sh`) where they are packaged (MSYS2), not only the Ubuntu cross-build; `packaging/tests/workflow.sh` keeps that step in place.
- Fix: `fps_limit = 1` (any number below 10 or above 1000, which 0.6.0 refused) was read as frame generation on. It is refused again with a warning in `launcher.log` (`--fps-limit 1` is an error), and the setting keeps its default. `--key=value` flags read the old spellings too (`--which=2`, `--fps-limit=100`, `--rumble=off`).
- Fix (Windows): a second start looked for the open settings window by its title alone, so an Explorer window on a folder named "Screamer Trilogy" could be brought forward instead (and the player was not told the game is running). It now matches the window's class and title.
- Errors: a fatal error goes through the SDK's `report` on Windows: in `launcher.log`, printed when there is a console or a redirect, and in a message box when the launcher was started the interactive way (the settings window, then the game), also when its output is captured in a log. On Linux it is printed to stderr (the terminal or `screamer-play`'s log) and written to `launcher.log`.
- Updated rea-launcher-sdk to v0.3.2. On Linux, `screamer-play --scaler=pixel` style flags now reach the launcher as `--scaler pixel`.
- Docs: the README follows the rea launcher layout: problems and fixes as a table, current screenshots (JPEG, `docs/images/`), what you need, install steps for Windows, the Steam Deck and Linux, first run, the settings window and its looks, the gamepad layout, every option with its default and effect, where things live, troubleshooting, known limitations and an uninstall that backs up the saves first. The engine and gamepad internals moved to `docs/05-launcher-in-depth.md`. `linux/README.md` has an Environment section and the one-run `--scaler`/`--resolution`.
- CI: a weekly `sdk-update` workflow opens a pull request when rea-launcher-sdk has a new tag (the bump and its Migration items; it never merges).
- Updated rea-launcher-sdk to v0.3.0. The game and saves folder fields are now named "Game folder" and "Saves folder" for screen readers (the hint text is their description).
- Window: with the gamepad off, the Buttons tab's layout cards are dimmed and tell screen readers why ("Turn on Gamepad in the Controls tab first."), like the button chips below them.
- Linux: `--scaler` lasts one run again instead of being saved into `launcher.cfg`; `screamer-play --play --scaler pixel --resolution 1280x720` gives gamescope those values for that run (the SDK's `REA_HELPER_KEYS`), and the next plain run uses `launcher.cfg` again. `--resolution` used to reach the game but not gamescope's size. Set `scaler` in the window or `launcher.cfg` to keep it.
- `--help` shows `--dosbox <program>` (it said `<folder>`) and the template says `dosbox` takes a dosbox-staging program. `launcher.log`'s launch lines (game, editions, fixes left out, paths, DOSBox's arguments and environment, how DOSBox ended) start with `info:`.
- One launcher at a time: on Windows a second start brings the open settings window forward, or says the game is already running (the SDK's named mutex). On every platform Play is refused while the game runs from the same runtime folder (`.screamer-running` in the runtime folder, locked while DOSBox runs and the saves are copied back; the system releases it however the launcher ends). The workspace's minimum Rust is now 1.95, as the SDK needs.
- Issue forms: a bug report form and the unknown-edition form in the family's layout (both ask which of the three games), plus a link to the SDK's issues for shared code. A failed `--check` ends with a link to the bug report form; an unknown build still links the unknown-edition form.
- Window: the box art is an image named for screen readers ("Screamer 2 box art"), and the game name, studio line and art credit under it are read as one label (the SDK's `photo_caption`; the lines sit 2 px closer).
- Tests: the `linux/tests` suites point `HOME` and every `XDG_*` folder at a temporary folder (`linux/tests/lib/isolate.sh`) and fail if the player's real `screamer-launcher` config or data folder changed; `gpu-env.sh` kept the caller's `XDG_CONFIG_HOME`, so it could create files in the real `~/.config/screamer-launcher/`. The real-game test is `#[ignore]`d and runs only with `SCREAMER_GAME_DIR=… cargo test -- --ignored`. Golden snapshots of `--help`, the template and what each look and a few option combinations write (`crates/screamer-launcher/tests/snapshots/`).
- Docs: README options table, where files live on Windows and Linux and how to uninstall, credits, "Built on rea-launcher-sdk", a Contributing section (game issues here, shared code at the SDK), corrected build prerequisites and licence (MIT OR Apache-2.0); new `docs/RESEARCH.md`, `docs/CONTRIBUTIONS.md` (PCGamingWiki drafts S1–S9) and a per-option verification matrix in `docs/RUNTIME_NOTES.md`; AGENTS.md points to the SDK standards and records the owner's decisions. Fixed doc errors: the Glide OVL hashes (also in `edition.rs`; the launcher tells the files apart by size, so nothing changes), F5's file offset (`0x0EC02F`), F2's description and the E5 byte offsets.
- Window: the game name and credits under the box art sit on solid navy (no small text over the picture), and "not found in this folder" says what to do next.
- Settings: one option table (`config::OPTIONS`) now builds `--help`, the commented `launcher.cfg` template, the checks of file values and flags, and the window's labels and descriptions; a test fails when the window and the command line differ. Every window option has a flag and a key: new `--frame-generation`, `--scaler` (remembered in `launcher.cfg`, like `--game` and `--which`, for `screamer-play`), and the Picture tab has a Scaler row on Linux. Messages for bad values come from the table (e.g. `--which needs screamer, screamer2 or screamer-rally, not 4`).
- Settings: the Frame rate choice (30 / 50 / 100 FPS) is now one **Frame generation (100 FPS)** switch (`frame_generation = on|off`, default off): 30 and 50 FPS ran the game the same way, at its fixed 50 Hz. `fps_limit` is still read (60 or more is frame generation on) and is retired when the window saves. Vsync is a plain switch (default on): "As the game" ran DOSBox with vsync on, as On did.
- Window: the Picture tab shows Renderer, Display, Shader and (Linux) Scaler as chip rows, then two pairs of switches (Widescreen and Extended draw distance; Vsync and Frame generation), and a help board that explains the setting under the pointer or the focus; the "Frame Gen ready" summary line is gone. A deadzone, rumble or window size saved in `launcher.cfg` that the chips don't offer gets its own chip and is kept. Disabled choices say why (on hover, to screen readers, and as a line in the Controls and Buttons tabs when the gamepad is off). The box art carries a credit line.
- `--help` prints to stdout and exits 0, and documents the `--settings` exit codes (0, 3, 4), `fullscreen` and `--controllers`. `--check` no longer saves `--game`/`--which` into `launcher.cfg`, and logs what it found.
- The first run writes the recommended look for the screen into `launcher.cfg` (Steam Deck look on a Deck, Enhanced elsewhere). The `launcher.cfg` template now lists every option commented out with its values; a setting left out uses the default.
- An executable with a game's name but an unknown build (SHA-256 not in the edition table) is refused with its SHA-256 and a link to the new issue template, in the window, `--check` and `launcher.log`, instead of being ignored silently.
- `launcher.log` records each launch's decisions: the game and its folder, each executable's edition and SHA-256 and patch count, the fixes left out, the executable, runtime, saves and DOSBox paths, DOSBox's arguments and environment, and how DOSBox ended. `launcher.cfg` is written atomically.
- Windows: the folder picker is the SDK's native dialog (Unicode paths; the PowerShell picker read its output in the console code page).
- Fix (Windows): `ScreamerLauncher.exe` built with MinGW's GNU ld 2.47 crashed before `main` (even `--help`): the linker left 53 of Rust std's `kernel32` imports outside every import descriptor, so they were never resolved. The Windows build now links with LLD (`.cargo/config.toml`; MSYS2's `mingw-w64-x86_64-lld` in CI), and CI runs the Windows build's tests headless under Wine.
- Build on rea-launcher-sdk v0.2.0: the settings window now uses the SDK's widgets (chips, toggles, look and game cards, tabs, folder fields) with Screamer's sizes (`Metrics`), so every control has a keyboard focus ring and reports its name, role, state and disabled reason to screen readers; the current tab is drawn in full white again. Control borders are lighter (`#5d6e90`) to reach 3:1 contrast. The window fits the screen's scale on native Windows and Linux as before. `screamer-play` tests use the SDK's `REA_FUNCTIONS_ONLY`/`REA_PLAY_HERE` convention (the old `SCREAMER_PLAY_DIR`/`SCREAMER_PLAY_FUNCTIONS_ONLY` hooks are gone). On Windows the display and GPU are read through the SDK's display module, and the one remaining Win32 call (WinMM joystick, which also sees non-XInput pads) lives in `src/win32.rs`.
- Build on the shared [rea-launcher-sdk](https://github.com/akitaonrails/rea-launcher-sdk) v0.1.0: the runtime folder sync, save mirroring, folder overlap check, `launcher.cfg` reading and editing, `launcher.log`, window sizing, theme and fonts come from its Rust crates; `screamer-play` runs on its `rea-play.sh` library (shipped beside it in the zip and the AppImage); the AppImage is built by its builder and CI uses its reusable workflows. The settings, files, CLI and `screamer-play` commands are unchanged. Small differences that come with it: unknown `launcher.cfg` keys are noted in `launcher.log`, `;` also starts a comment, saving a commented-out `#key =` setting fills it in place, a `launcher.cfg` that is not UTF-8 is read as Latin-1, `×` is accepted in sizes, `screamer-play` writes the settings window's output to `settings.log` and says when the window was closed or failed, reads `launcher.cfg` next to `ScreamerLauncher` first (as the launcher does) and turns an unknown `scaler` into `fsr`, and on a first save sync a runtime-only save is copied to the saves folder at launch rather than at exit.
- Fix: the runtime folder no longer symlinks files and whole directories into the user's game folder, which let the game write into it. Files are hard-linked (code and drivers only) or copied one at a time into real directories, launcher writes replace whole files, and a manifest of size and modification time brings changed source files in again while keeping the game's saves and replays. Runtime folders from older versions are converted on the next launch.
- Refuse a runtime or saves folder that lies inside the game folder (or contains it), resolving symlinks, `..` and folders that do not exist yet, before anything is written.
- Save sync between the runtime folder and the saves folder no longer overwrites unconditionally. The runtime folder records each save's size and modification time as of the last sync (`.screamer-saves`): at launch a save changed in the saves folder wins (even a restored older backup), otherwise one changed in the runtime folder (a session that ended before its saves were copied back) is copied out; at exit a save is copied back whenever its contents differ. Saves with no recorded state yet: the newer one wins.
- Fix (Linux): `resolution = fullscreen` reached gamescope as `-w fullscreen -h fullscreen`. `screamer-play` now validates `WIDTHxHEIGHT` (any case or spacing), uses the screen size for `fullscreen` (`SCREAMER_SCREEN` overrides the xrandr probe) and keeps 1920x1080 for `original` and anything malformed, including a `0` width or height.
- Fix: a resolution above 1920x1080 (e.g. `3840x2160`) was silently turned into fullscreen when `launcher.cfg` was read. It is now kept as written and shown as its own choice in the Picture tab; only when such a size (above 1920x1080) is larger than the screen (DOSBox cannot open such a window) does the launcher play fullscreen, with a warning. Sizes up to 1080p are passed on unchanged as before, e.g. 1920x1080 on a Steam Deck in Game Mode.
- Fix (Linux): with no `scaler` saved, `screamer-play` defaulted gamescope to `nearest` while `launcher.cfg`'s template and the settings window default to `fsr`; it now uses `fsr` too.
- Fix: the settings window read the monitor size in logical points, so on a scaled display (e.g. a Steam Deck or a 4K screen at 150–200%) it missed the Steam Deck and picked the wrong zoom. The size is now converted to pixels.
- When no settings window can be made (no display or OpenGL), the launcher now plays with the saved settings (and `--settings` exits with code 4, which `screamer-play` already treats as play) instead of stopping with an error. If the window opened and then failed, the game does not start, since it would use settings the player may have just changed. Warnings and errors are written to `launcher.log` next to `launcher.cfg`; on Windows a fatal error is also shown in a message box when the launcher was started the interactive way (settings window, then the game), never for `--check`, `--no-window`, `--settings`, `--controllers` or argument errors from scripts.
- Linux: `screamer-play` now runs each game in its own session and records its pid with its start time, so `status` and `stop` never trust a stale or reused pid and `stop` ends the whole game (gamescope, launcher and DOSBox). Every launch waits for the game to end, and an interrupted `screamer-play` waits for the game it stops (so saves are copied back) before removing the lock. A lock left by an older `screamer-play` (pid only) still counts as running while that process lives, and `stop` ends it. Passing an unknown command with no launcher found is now a clear error instead of `exec ""`. Add `linux/README.md` and the `linux/tests/supervision.sh` test (run in CI).
- Docs: the `rumble` setting is described as what it does (rumble when braking hard in a race), not kerbs, gravel, skids and walls; `--controllers` is described as listing the connected pads (it never logged axis or button events).
- Fix: a symbolic link in the game folder (or a linked `GLIDE2X.OVL` fallback) was hard-linked as the link itself, leaving a broken or user-folder-pointing link in the runtime. The file it points to is now linked or copied.
- Fix (Unix): files copied into the runtime and saves folders were made writable by everyone (mode 0666); only the owner's write permission is added now. A read-only file in the game folder is copied instead of hard-linked.
- Fix: the runtime/saves overlap check refused to launch when a folder could not be canonicalized for a reason other than "not found" (Windows RAM disks, `subst` drives, some network shares); such paths are now compared as written, normalized.
- Fix: runtime staging is more forgiving of unusual game folders. When a CD image is mounted from the game folder, every CD-image file (`.iso`, `.gog`, `.bin`, `.img`, `.cue`, `.ins`, `.ccd`, `.sub`, `.mds`, `.mdf`) and every file its cue sheet names (any case, DOS `\` and `..\` paths) stays there instead of being copied. An unreadable subfolder is skipped with a warning in `launcher.log` instead of stopping the launch, and a symbolic-link loop is not followed.
- CI: check dependencies with `cargo audit` (RustSec advisories) and `cargo deny check` (licences, sources; `deny.toml`).

## 0.6.0 - 2026-11-01

- Add optional E6 extended draw distance to the Enhanced and Steam Deck presets: managed animated objects are visible 20% farther away in Screamer, while Screamer 2 and Screamer Rally use twice the original scenery/object admission radius across all supported renderers.
- Verify every E6 edit against the exact executable SHA-256, original bytes, and LE relocation records; keep the user's game directory read-only and test Original-versus-Enhanced runtime copies byte for byte.
- Add opt-in admission-count telemetry for runtime verification without affecting normal play.
- Retain the in-place Screamer 2/Rally implementation that completed a Rally race segment; discard experimental out-of-line guard variants that reproduced the first-render exit.
- Build Linux zip, AppImage, Windows zip, and recursive corresponding-source archives in GitHub Actions with pinned actions, checksums, and build provenance attestations.
- Link the controller/telemetry hooks directly into the bundled DOSBox on Linux and Windows, and package the required shared runtime libraries.

## 0.5.0

- Initial self-contained launcher for Screamer, Screamer 2, and Screamer Rally with exact-edition fixes, enhanced display presets, modern controller support, and bundled DOSBox Staging.
