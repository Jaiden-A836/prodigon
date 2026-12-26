# Prodigon

Retro first-person shooter in Rust and Bevy, in the style of Quake (1996).

Before changing anything the player sees or hears, read
[docs/quake-style-guide.md](docs/quake-style-guide.md). The specifications in
[docs/designs-and-ideas](docs/designs-and-ideas/README.md) are a general guide;
the style guide wins where they differ.

[docs/README.md](docs/README.md) indexes the reference docs; update the matching
page when behaviour changes.

- `crates/prodigon-sim`: headless game simulation.
- `crates/prodigon`: rendering, audio, input and UI.
