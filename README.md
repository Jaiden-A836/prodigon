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

## Layout

- `crates/prodigon-sim`: headless, fixed-step game simulation.
- `crates/prodigon`: window, rendering, audio, intro, HUD and menus.
- `docs/designs-and-ideas`: design documents.

## Develop

```bash
cargo test
```

```bash
cargo clippy --all-targets
```
