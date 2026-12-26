# Adding content

Where to change code for each kind of addition. Read the
[style guide](../quake-style-guide.md) before adding anything seen or heard.
After any of these, run `cargo test`, then look with `--capture` or listen with
`--render-audio` ([development](development.md)).

## Monster

A new look or a new behavior can be added separately. The four monsters are
`Kind` values chosen from a `Role` and whether the enemy is ranged
([monsters](../game/monsters.md)).

1. Behavior, in `prodigon-sim/src/enemy.rs`: for a new role, extend `Role`,
   `Role::spec`, `Role::name`, `stagger`, `react` and `choose_attack`; for a new
   attack, extend `Attack`, `Attack::spec` and `execute`.
2. Score: `Stats::score_kill` in `prodigon-sim/src/lib.rs`.
3. Spawning: `composition` in `prodigon-sim/src/director.rs`.
4. Look, in `render/monsters.rs`: add a `Kind`, list it in `Kind::ALL`, map it
   in `Kind::of`, give it `standing` and `lying` heights, write its model
   function and add it to `model`, then cover it in the pose functions (`idle`,
   `walk`, `windup`, `strike`, `recover`, `pain`, `death`).
5. Skin: `paint` in `render/skins.rs`.
6. Sounds: `Sight`, `Windup`, `Pain` and `Die` recipes in `audio/synth.rs`.
7. Gait: `gait` in `render/actors.rs`.
8. Add its expected height to `models_match_their_hitboxes`.

## Weapon

See [weapons](../game/weapons.md). Three is assumed in several places.

1. `prodigon-sim/src/weapons.rs`: extend `Weapon`, `Weapon::ALL`,
   `Weapon::spec`, the `cooldowns` and `secondary` arrays of `Arsenal`, and the
   secondary fire in `arsenal`.
2. `Buttons::weapon` in `prodigon-sim/src/input.rs`.
3. `controls.rs`: a new `Action`, its default binding, `held` and `latch`. Add
   its row to the controls tab in `ui/settings_panel.rs`.
4. Model: `render/guns.rs` (a model function listed in `guns`, painted by
   `paint`).
5. Animation: kick and stroke in `render/viewmodel.rs`.
6. Tracer and impact: the `Shot` arm of `react` in `render/fx.rs`.
7. Sound: a new `Sfx` and its arm in `from_events` in `audio.rs`.
8. HUD slot: `arsenal` and `reticle` in `ui/hud.rs`.
9. A `Shot::Arms` screenshot in `capture.rs`.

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

See [sectors](../game/sectors.md). All in `prodigon-sim/src/arena.rs`.

1. Raise `LAYOUTS`.
2. Add a match arm in `Arena::for_sector` with its blocks, barrels, slag pools
   and name.
3. Gates, anchor posts, the terminal, vents and torches are shared by all
   layouts; keep them clear.

The level mesh and lighting are built from the data, so `render/world.rs` needs
no change unless there is a new `BlockKind` (then also `texture_of`).
`spawn_points_are_clear_of_blocks` and the playtest bot check the result.

## Mutator

1. Add a variant to `Mutator` in `prodigon-sim/src/director.rs` and its `name`.
2. Include it in the random choice in `Director::new`, which currently picks
   between two with one coin toss.
3. Gameplay effect: in `director::run`, as venting does.
4. Visual effect: `light_mood` in `render/world.rs`, as blackout does.

The HUD shows the name automatically.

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
