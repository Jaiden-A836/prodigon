# Architecture

How the code is split and how a frame runs. See also
[simulation events](simulation-events.md), [development](development.md),
[testing](testing.md), [adding content](adding-content.md) and the
[game overview](../game/overview.md).

## Crates

| Crate | Purpose | Main dependencies |
| --- | --- | --- |
| `crates/prodigon-sim` | Headless, deterministic simulation at 60 ticks a second | `bevy` (no default features), `fastrand` |
| `crates/prodigon` | Window, rendering, audio, input, intro, menus and HUD | `prodigon-sim`, `bevy`, `bevy_egui`, `leafwing-input-manager`, `fundsp`, `noise`, `font8x8`, `directories`, `serde` |

The dependency goes one way: the app depends on the simulation, never the
reverse.

## Simulation modules

| Module | Contents |
| --- | --- |
| `lib.rs` | `SimPlugin`, the `SimTick` schedule, `SimRng`, `SimTime`, `Stats`, `start_run` |
| `input.rs` | `PlayerInput` and `Buttons` |
| `player.rs` | `Player`, movement, damage and regeneration |
| `vitals.rs` | Plating and health |
| `weapons.rs`, `weapons/` | `Arsenal`, gun-bash, grenade; guns, firing, hits and projectiles |
| `mission.rs`, `contract.rs`, `loot.rs` | Encounters, objectives, bonus conditions, pickups |
| `campaign.rs`, `region.rs`, `base.rs` | Saved profile, offers, regions, the base |
| `props.rs` | Things standing about a room |
| `enemy.rs` | `Role`, `Attack`, `AiState`, `Enemy`, `Body` and the one state machine |
| `hazards.rs` | Projectiles, grenades, barrels, blasts, waves and area hazards |
| `director.rs` | `Director`, waves, gates, mutators, sectors and the terminal |
| `arena.rs` | `Arena`: layouts, blocks, doors, floor height, spawn points and ray casts |
| `arena/` | `tiles`, `templates`, `grid`, `rooms` (48 templates) and `layout` (the generator) |
| `seed.rs` | Separate random streams drawn from one seed |
| `nav.rs`, `physics.rs` | Enemy routing and body collision |
| `events.rs` | [`SimEvent`](simulation-events.md) |
| `tuning.rs` | Balance constants, see [tuning](../game/tuning.md) |

## App modules

| Module | Contents |
| --- | --- |
| `main.rs` | Command line, plugin list, windowed or offscreen start |
| `flow.rs` | `Screen` states, `Intent` messages, `transition` |
| `controls.rs` | Bindings, mouse look, and the fixed step that runs `SimTick` |
| `settings.rs` | Settings, save data and window settings |
| `intro.rs` | Opening sequence clock, camera and sound cues |
| `drive.rs` | `--drive` control from a file |
| `icon.rs` | Dock icon |
| `capture.rs` | `--capture` screenshots |
| `palette.rs` | Shared colors |
| `render.rs`, `render/` | [Rendering](../presentation/rendering.md), [models and animation](../presentation/models-and-animation.md), [effects](../presentation/effects.md) |
| `audio.rs`, `audio/` | [Sound effects](../presentation/sound-effects.md), [music](../presentation/music.md), mixer |
| `ui.rs`, `ui/` | [Interface and HUD](../presentation/ui-and-hud.md) |

## The boundary between them

A front end does three things:

1. Writes the `PlayerInput` resource.
2. Runs the `SimTick` schedule.
3. Reads components, resources and `SimEvent` messages.

The simulation never renders, plays sound or reads a device. All of its
randomness comes from `SimRng`, so one seed and one input sequence replay the
same run. The app, the tests and the playtest bot all drive it this way.

## The simulation tick

`SimTick` runs these systems in order, and only while the player is alive:

1. `advance_time`
2. `director::signals`, `director::run`
3. `arena::open_doors`, `player::movement`
4. `weapons::arsenal`
5. `hazards::shove`, `grenades`, `barrels`, `blasts`
6. `enemy::think`, `enemy::separate`
7. `hazards::bolts`, `hazards::areas`
8. `director::interact`
9. `player::regenerate`
10. `cool_chain`, `latch_input`

`latch_input` stores this tick's buttons so the next tick can tell a press from
a hold.

## The app frame

| When | What runs |
| --- | --- |
| `PreStartup` | Textures are built, then the cameras and low resolution target |
| `PreUpdate` | Mouse look and the button latch, in game only |
| `FixedUpdate` (60 Hz) | `controls::simulate` fills `PlayerInput` and runs `SimTick`, in game only |
| `Update` | Screen changes, camera, actors, effects, view model, audio |
| `PostUpdate` | The material mood (lighting) is applied |
| `EguiPrimaryContextPass` | Menus and HUD draw over the scene image |

Buttons tapped between two fixed steps are latched so none is lost.

## Screens

`Screen` is one of `MainMenu`, `Intro`, `InGame`, `Paused`, `Settings` or
`GameOver`. Code asks for a change by writing an `Intent`; `transition` decides
whether it is allowed.

| From | Intent | To |
| --- | --- | --- |
| Main menu | `Play` | Intro (new run), or In game once the intro has been seen |
| Main menu | `Quit` | Exit |
| Main menu, Paused | `OpenSettings` | Settings |
| Settings | `Back` | Wherever it was opened from |
| Intro | `IntroDone` | In game (new run) |
| In game | `Pause` (Esc or lost focus) | Paused |
| In game | `Died` | Game over |
| Paused | `Resume` | In game |
| Paused, Game over | `Restart` | In game (new run) |
| Paused, Game over | `MainMenu` | Main menu (new run) |

One transition happens per frame. A new run calls `start_run` with a seed taken
from the clock. Game over ignores input for `DEATH_FREEZE` (0.8 seconds).

A change of the `Arena` resource (restart or next sector) rebuilds the level and
clears corpses, gibs, particles and decals.
