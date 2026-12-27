# Development

Building, running and looking inside the game. See also [testing](testing.md)
and [architecture](architecture.md).

## Toolchain

Rust 1.97 or newer, edition 2024. There is no toolchain file and there are no
asset files to fetch: textures, models, sounds and music are all made by code.

## Build and run

```bash
cargo run --release
```

```bash
cargo run
```

```bash
cargo clippy --all-targets
```

| Profile | Settings |
| --- | --- |
| `dev` | `opt-level = 1`, dependencies at `opt-level = 3` |
| `release` | Thin LTO, one codegen unit, stripped |

The first build compiles Bevy and takes a while.

Clippy allows `too_many_arguments` and `type_complexity`, which Bevy systems
trigger routinely.

## Command line

```text
prodigon [--reset-save] [--data <directory>] [--capture <directory>] [--render-audio <directory>]
         [--drive <directory>]
```

Pass flags after `--` when going through Cargo.

| Flag | Effect |
| --- | --- |
| `--reset-save` | Starts a new war, leaving every slot as it was |
| `--data <directory>` | Keeps saves and settings there, for testing |
| `--capture <dir>` | Renders each screen to PNG files without opening a window, then exits |
| `--render-audio <dir>` | Writes the sounds and music to WAV files without opening an audio device, then exits |
| `--drive <dir>` | Runs without a window or sound and takes commands from `<dir>/commands` |

An unknown argument prints the usage line and exits with an error.

## Driving the game

`--drive` plays the game from a text file, for checking it without a window on
screen. Append one command a line to `<dir>/commands`; screenshots and the game
state are written to the same directory.

| Command | Effect |
| --- | --- |
| `key NAME frames`, `mouse left\|right frames` | Holds a key or button |
| `look dx dy`, `face X Z`, `aim` | Turns the view; `aim` picks the nearest enemy in sight |
| `click X Y` | Clicks the interface |
| `warp X Z`, `near` | Moves the player to a spot, or beside the closest enemy |
| `wait N` | Lets N frames pass |
| `shot NAME`, `state` | Writes `NAME.png`, or `state` |
| `quit` | Ends the run |

## App bundle and icon

```bash
scripts/bundle-macos.sh
```

This builds `target/Prodigon.app`. The icon is drawn by `scripts/make-icon.py`
into `crates/prodigon/assets/icon.png`; a bare `cargo run` also shows it in the
Dock.

## Screenshots

The directory is created if it does not exist.

```bash
mkdir -p .ai/tmp/shots && cargo run -- --capture .ai/tmp/shots
```

It writes 17 images at 1280x720: menus, the three settings tabs, four intro
moments, combat, the roster, pause, game over, a monster lineup, a grenade blast
and the three weapons. Capture mode plays no sound and neither reads nor writes
settings or saves, so it always shows the defaults. It still needs a GPU.

To add a screen, add a `Shot` to `SHOTS` in `capture.rs` and set it up in
`prepare`.

## Audio files

```bash
cargo run -- --render-audio .ai/tmp/audio
```

| Output | Contents |
| --- | --- |
| `sfx/*.wav` | The first take of every effect, mono |
| `music.wav` | The score stepping through calm, alert, combat, frenzy and calm |
| `fight.wav` | A scripted 14 second skirmish through the game's mixer |

The sample rate is 32 kHz, 16 bit.

## Settings and save files

Both are JSON in the platform's configuration directory, under `prodigon`.

| Platform | Directory |
| --- | --- |
| macOS | `~/Library/Application Support/prodigon` |
| Linux | `~/.config/prodigon` |
| Windows | `%APPDATA%\prodigon\config` |

| File | Holds |
| --- | --- |
| `settings.json` | Volumes, mute, display mode, resolution, field of view, V-Sync, vertex jitter, sensitivity, key bindings |
| `save.json` | The slot played last |
| `saves/*.json` | One file for each saved game, with a `.bak` copy |

Missing fields take their defaults. A file that cannot be parsed is ignored with
a warning, and defaults are used.

| Setting | Default |
| --- | --- |
| Master / effects / music volume | 0.6 / 0.75 / 0.3 |
| Display | Windowed, 1280x720 |
| Horizontal field of view | 90 |
| V-Sync, vertex jitter | On |
| Sensitivity | 1.25 |

The music volume is stored as `music` (older files using `ambient` still load). The resolution applies in windowed mode
only.

## Troubleshooting

| Symptom | Check |
| --- | --- |
| The intro does not play | It only plays for a new save; start a New War |
| Controls or volumes are wrong | Delete `settings.json` to return to defaults |
| `--capture` writes nothing | The directory must already exist |
| The game pauses by itself | It pauses when the window loses focus |
| Low frame rate in `cargo run` | Use `--release` |
| Build fails on an old compiler | Update to Rust 1.97 or newer |
