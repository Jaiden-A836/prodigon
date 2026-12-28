# Command line

Every flag, and the two file-driven modes. See also
[development](development.md) and [testing](testing.md).

```text
prodigon [--reset-save] [--data <directory>] [--capture <directory>]
         [--render-audio <directory>] [--drive <directory>]
```

Pass flags after `--` when going through Cargo.

| Flag | Effect |
| --- | --- |
| `--reset-save` | Starts a new war instead of the last one played; existing slots are left as they are |
| `--data <directory>` | Keeps [saves and settings](../guide/settings-and-saves.md) there instead of the usual folder, also in `--capture` and `--drive` |
| `--capture <directory>` | Renders screens to PNG files without a window, then exits |
| `--render-audio <directory>` | Writes sounds and music to WAV files without an audio device, then exits |
| `--drive <directory>` | Runs without a window or sound and takes commands from a file |

A missing value or unknown argument prints an error and the usage line, and
exits with an error.

## Driving the game

```bash
cargo run --release -- --drive .ai/tmp/drive
```

The directory is created if needed. Append one command a line to
`<directory>/commands`. A line is read once it ends in a newline. Commands run in
order, at most one a frame, at 60 frames a second. Screenshots and the state file
are written to the same directory. Without `--data`, nothing is read from or
saved to your own files.

| Command | Effect |
| --- | --- |
| `key NAME [frames]` | Holds a key (2 frames by default) |
| `mouse left\|right [frames]` | Holds a mouse button (2 frames by default) |
| `look DX DY` | Moves the mouse by that much |
| `click X Y` | Left-clicks the interface at that point |
| `wait N` | Lets N frames pass |
| `face X Z` | Turns toward a point on the ground plan |
| `aim` | Turns toward the nearest living enemy in clear view |
| `warp X Z` | Puts the player on the floor at that spot |
| `near` | Puts the player 5 m from the closest living enemy, facing it |
| `prop KIND` | Puts the player by the first prop of that kind (the `PropKind` name, any case) |
| `seek [door]` | Puts the player by the mission's key, or with `door` by the locked door |
| `room N` | Puts the player in room number N, looking across it |
| `deck [N]` | Puts the player beside the Nth wide walkway |
| `shot [NAME]` | Writes `NAME.png` (default `shot.png`) |
| `state` | Writes `state`: screen, arena, player position, yaw and health, and one line per enemy |
| `quit` | Ends the run |

Key names: `W A S D E F G Q R C V`, `Space`, `Shift` (left), `Ctrl` (left),
`Escape`, `Enter`, `Tab`, `1` to `4`.

## Screenshots

```bash
cargo run -- --capture .ai/tmp/shots
```

Writes 98 images at 1280x720, covering menus, the intro, fights, monsters,
weapons, base panels, regions and props, then exits. The names are in `SHOTS` in
`crates/prodigon/src/capture.rs`. No sound plays. Without `--data` it shows
default settings and saves nothing. It renders on the GPU.

To add a screen, add an entry to `SHOTS` and set it up in `prepare`.

## Audio files

```bash
cargo run -- --render-audio .ai/tmp/audio
```

| Output | Contents |
| --- | --- |
| `sfx/*.wav` | The first take of every effect, mono |
| `music.wav` | The battle score: calm, alert, combat, frenzy, calm (73 s) |
| `music-menu.wav`, `music-intro.wav`, `music-paused.wav`, `music-cleared.wav`, `music-death.wav`, `music-base.wav` | 30 s of each other theme |
| `fight.wav` | A scripted 14 s skirmish through the game's mixer |

The files are 32 kHz, 16 bit. All but the effects are stereo.
