# Development

Building, running and packaging. See also [command line](command-line.md),
[testing](testing.md) and [architecture](architecture.md).

## Toolchain

Rust 1.97 or newer, edition 2024. There is no toolchain file. Textures, models,
sounds and music are made by code; the only asset file is the app icon.

## Build and run

```bash
cargo run --release
cargo run
cargo clippy --all-targets
```

| Profile | Settings |
| --- | --- |
| `dev` | `opt-level = 1`, dependencies at `opt-level = 3` |
| `release` | Thin LTO, one codegen unit, stripped |

The first build compiles Bevy and takes a while. Clippy allows
`too_many_arguments` and `type_complexity`.

## App bundle and icon

```bash
scripts/bundle-macos.sh
```

This makes a release build and writes `target/Prodigon.app` (macOS). The icon is
`crates/prodigon/assets/icon.png`, drawn by `scripts/make-icon.py`. A bare
`cargo run` on macOS also shows it in the Dock.

## Looking inside the game

[`--drive`, `--capture` and `--render-audio`](command-line.md) run the game
without a window or audio device.

## Troubleshooting

| Symptom | Check |
| --- | --- |
| The intro does not play | It only plays for a war that has not seen it; choose New War |
| Controls or volumes are wrong | Delete `settings.json` to return to [defaults](../guide/settings-and-saves.md) |
| The game pauses by itself | It pauses when the window loses focus |
| Low frame rate in `cargo run` | Use `--release` |
| Build fails on an old compiler | Update to Rust 1.97 or newer |
