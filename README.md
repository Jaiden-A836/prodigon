# Prodigon

A retro first-person shooter built with Rust and Bevy. Go down from the Bastion,
take the war for Earth back area by area, and come home with new weapons and
survivors. Monsters telegraph every attack, kills heal, and it all looks and
sounds like 1996.

## Run

Needs Rust 1.97 or newer.

```bash
cargo run --release
```

## Play

- A campaign of missions picked at the war table, with rulers to kill.
- A base to walk: armoury, workbench, firing range, pit and trophy hall.
- Weapons built from types and parts, plus uniques, suit modules and relics.
- Levels with stairs, galleries and water, generated from a seed.
- Music and sound synthesized while you play.

| Action                | Binding              |
| --------------------- | -------------------- |
| Move                  | W A S D              |
| Sprint / jump / slide | Shift / Space / Ctrl |
| Fire / secondary      | Left / right mouse   |
| Gun-bash / grenade    | F / Q                |
| Weapons               | 1 2 3 4              |
| Use                   | E                    |
| Pause                 | Esc                  |

[Getting started](docs/guide/getting-started.md) has the first session,
[controls](docs/guide/controls.md) every binding, and
[command line](docs/engineering/command-line.md) every flag.

## Documentation

[docs/README.md](docs/README.md) indexes everything.

## Layout

- `crates/prodigon-sim`: headless, fixed-step game simulation.
- `crates/prodigon`: window, rendering, audio, intro, HUD and menus.
- `docs`: player, game, presentation, engineering and design pages.

## Develop

```bash
cargo test --release
```

```bash
cargo clippy --all-targets
```

See [testing](docs/engineering/testing.md) and
[development](docs/engineering/development.md).
