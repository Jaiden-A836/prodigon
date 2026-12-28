# Adding content

Where to change code for each kind of addition. Read the
[style guide](../quake-style-guide.md) before adding anything seen or heard.
After any of these, run `cargo test`, then look with `--capture` or listen with
`--render-audio` ([command line](command-line.md)).

## Monster

1. An entry in `prodigon-sim/src/enemy/species.rs`; a new attack goes in
   `enemy/attacks.rs`.
2. Its model and poses in `render/monsters/`, skin in `render/skins.rs`.
3. Voice recipes in `audio/synth.rs`.

## Weapon type or part

1. A row in `frames!`, `parts!` or `twists!` in `prodigon-sim/src/weapons/gun.rs`
   (sights and stocks: `fittings!` in `weapons/items.rs`).
2. Behavior, if new, in `weapons/fire.rs`, `resolve.rs` or `shots.rs`.
3. Model in `render/guns/`, sound in `audio/synth.rs`.

## Room, prop, objective, mutator, contract

- Room: a shape or furnishing in `arena/layout.rs`, and its names per region; the layout tests check it.
- Prop: `PropKind` in `props.rs`, its shape in `render/props.rs`.
- Objective: `Objective` in `mission.rs`, and teach the bot in `playtest.rs`.
- Mutator: `Mutator` in `director.rs`, its effect where it acts.
- Contract: `Contract` in `contract.rs`.

## Sound

See [sound effects](../presentation/sound-effects.md).

1. Add a variant to `Sfx` in `audio/synth.rs`.
2. List it in `Sfx::all`.
3. If it repeats often, give it more takes in `Sfx::takes`.
4. Add its recipe to `render`.
5. Play it: from a simulation event in `audio::from_events`, by writing
   `Play(sfx)`, or from menus by pushing to `UiSounds`.

`every_effect_is_audible_and_within_range` covers every entry of `Sfx::all`.

## Arena

See [sectors](../game/sectors.md).

1. Draw the map in `prodigon-sim/src/arena/templates.rs`. Tiles are 2 m; the
   marks are listed at the top of `arena/tiles.rs`. Keep a one tile wall ring.
2. Raise `LAYOUTS` in `arena.rs` and add a match arm in `Arena::for_sector` with
   the map, its barrels and its name.
3. Gates, anchor posts, the terminal, vents and torches are shared by all
   layouts; keep them clear.

The level mesh and lighting are built from the data, so `render/world.rs` needs
no change unless there is a new `BlockKind` (then also `Theme::texture` in `render/world/theme.rs`).
`spawn_points_are_clear_of_blocks` and the playtest bot check the result.

## Mutator

1. Add a variant to `Mutator` in `prodigon-sim/src/director.rs`, list it in
   `Mutator::ALL` and give it a `name`. Missions draw from `ALL`.
2. Numbered sectors only choose between venting and blackout, in `Director::new`.
3. Gameplay effect: where it acts, for example in `director::run`,
   `mission.rs` or `start_mission`.
4. Visual effect: `light_mood` in `render/world.rs`, as blackout does.

## Effect

See [effects](../presentation/effects.md). All in `render/fx.rs`.

- Particles: call `Particles::spray` with a `Spray`; add a `Ramp` for new colors.
- Marks: `Decals::add` with a `Mark`; a new mark needs a cell in `decal_atlas`.
- Light: `Flashes::add`.
- Camera feedback: the fields of `Feel` (trauma, hitstop, kick, dip, color
  washes).

Trigger it from the event's arm in `react`, or from `ambient` for something that
runs all the time.

## HUD element

See [interface and HUD](../presentation/ui-and-hud.md). In `ui/hud.rs`:

1. Write a drawing function that takes the `Painter` and the data it shows.
2. Call it from `hud`.
3. Draw text with `widgets::text` and frames with the helpers in `ui/widgets.rs`.
4. For timed feedback, add a field to `Feedback` and set it in `feedback`.

The status bar is `BAR` pixels high in a layout designed at 720 lines. Keep the
center of the screen clear.
