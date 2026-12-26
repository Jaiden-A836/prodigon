# Prodigon

A first-person 3D combat game built with Rust and Bevy. Readable enemy
telegraphs, constant movement, health earned by killing, and a low-resolution
software-renderer look.

## Run

Needs Rust 1.97 or newer.

```bash
cargo run --release
```

Flags:

- `--reset-save` clears the save, so the intro plays again.
- `--capture <dir>` renders screenshots of each screen without opening a window.
- `--render-audio <dir>` writes every sound effect, the music and a mixed fight
  to WAV files without opening an audio device.

## Controls

| Action                   | Binding            |
| ------------------------ | ------------------ |
| Move                     | W A S D            |
| Sprint / jump / slide    | Shift / Space / Ctrl |
| Primary / secondary fire | Left / right mouse |
| Gun-bash                 | F                  |
| Grenade                  | Q                  |
| Weapons                  | 1 2 3              |
| Use terminal             | E                  |
| Telemetry                | Tab                |
| Pause                    | Esc                |

Bindings can be changed under Settings.

## Combat

- Kills heal. Quick kills chain: five in a row starts overdrive, which fires
  faster.
- Heavy hits gib. Barrels explode, chain into each other, and can be shoved with
  E or a gun-bash.
- Each sector has three waves, the last from behind, and later sectors hit
  harder.

## Audio

The fight, main menu, intro, pause, cleared sector and game over each have their
own generated music.

All sound is synthesized. The music is composed while you play and follows the
danger: sparse when calm, full drums and riffs in a fight.

## Style

The art, animation, combat and audio direction is in
[docs/quake-style-guide.md](docs/quake-style-guide.md).

## Documentation

See [docs/README.md](docs/README.md).

## Layout

- `crates/prodigon-sim`: headless, fixed-step game simulation.
- `crates/prodigon`: window, rendering, audio, intro, HUD and menus.
- `docs/designs-and-ideas`: design documents.

## Develop

```bash
cargo test
```

A bot plays through the arenas as part of the tests. For a report of how long it
survives:

```bash
cargo test -p prodigon-sim pacing_report -- --ignored --nocapture
```

```bash
cargo clippy --all-targets
```
