# Architecture

How the code is split and how a frame runs. See also
[simulation](simulation.md), [simulation events](simulation-events.md),
[development](development.md), [testing](testing.md),
[adding content](adding-content.md) and the
[game overview](../guide/overview.md).

## Crates

| Crate | Purpose | Main dependencies |
| --- | --- | --- |
| `crates/prodigon-sim` | Headless simulation at 60 ticks a second | `bevy` (no default features), `fastrand`, `serde` |
| `crates/prodigon` | Window, rendering, audio, input, intro, menus, HUD and saves | `prodigon-sim`, `bevy`, `bevy_egui`, `leafwing-input-manager`, `fastrand`, `fundsp`, `noise`, `font8x8`, `directories`, `serde`, `serde_json`; `objc2` crates on macOS |

The app depends on the simulation, never the reverse.

## Simulation modules

| Module | Contents |
| --- | --- |
| `lib.rs` | `SimPlugin`, the `SimTick` schedule, `SimRng`, `SimTime`, `Stats`, run and mission start |
| `input.rs` | `PlayerInput` and `Buttons` |
| `player.rs` | First-person movement and survivability |
| `vitals.rs` | Health and the regenerating plating |
| `physics.rs` | Box bodies moving against the arena |
| `nav.rs` | The flow field enemies follow |
| `seed.rs` | Separate random streams from one seed |
| `events.rs` | [`SimEvent`](simulation-events.md) |
| `tuning.rs` | Gameplay numbers, see [tuning](../game/tuning.md) |
| `arena.rs` | `Arena`: blocks, doors, lifts, floor height, water, ray casts and the three sector layouts |
| `arena/tiles.rs` | A level as 2 m tiles, turned into blocks and pools |
| `arena/templates.rs` | The hand-made arena maps |
| `arena/grid.rs` | Lookup from ground to nearby blocks |
| `arena/layout.rs` | Grows a mission level from a seed |
| `director.rs` | Spawn queue, gates, mutators, waves and sectors |
| `mission.rs` | One trip into a level: fights, objective and exit |
| `situation.rs` | Three linked pieces of work that make up an area |
| `side.rs` | Optional jobs in an area |
| `surprise.rs` | Unlooked-for finds in an area |
| `contract.rs` | The optional bonus condition |
| `checkpoint.rs` | Where a quit area was left |
| `campaign.rs` | What lasts between missions |
| `world.rs` | The war: fronts, area trees and conditions |
| `region.rs` | Places a mission can be set |
| `turmoil.rs` | War events, recruits, the hunter and curses |
| `base.rs` | The Bastion and its stations |
| `garrison.rs` | The people at home and the newcomer's arrival |
| `story.rs` | Everything anyone says |
| `weapons.rs` | `Arsenal`, the weapon slots, gun-bash and grenade |
| `weapons/gun.rs`, `items.rs`, `kit.rs` | Weapon types and parts; rarity, stats and fittings; melee and grenade kinds |
| `weapons/fire.rs`, `resolve.rs`, `shots.rs` | Triggers, every blow landed, and things in flight |
| `gear.rs` | Unique weapon powers, curses, suit modules and relics |
| `enemy.rs` | The state machine every monster runs |
| `enemy/species.rs`, `attacks.rs`, `traits.rs` | Monster data, attacks and traits |
| `enemy/limbs.rs`, `support.rs` | Parts that come off; strains, parasites and auras |
| `boss.rs` | Rulers assembled from parts |
| `hazards.rs` | Bolts, grenades, barrels, ground hazards, waves and blasts |
| `burst.rs` | What each grenade kind does |
| `shove.rs` | Thrown monsters hurting themselves and each other |
| `props.rs` | Objects that can be broken, shoved or used |
| `playtest.rs` | The [playtest bot](testing.md#the-playtest-bot), test builds only |

`tests.rs`, `weapons/tests.rs` and `campaign/tests.rs` hold tests.

## App modules

| Module | Contents |
| --- | --- |
| `main.rs` | [Command line](command-line.md), plugin list, windowed or offscreen start |
| `flow.rs` | `Screen` states, `Intent` messages, `transition` |
| `controls.rs` | Bindings, mouse look and the fixed step that runs `SimTick` |
| `campaign.rs` | Loads and saves progress; moves between base, missions and the Pit |
| `saves.rs` | Save slots |
| `settings.rs` | Settings, file storage and window settings |
| `drive.rs` | `--drive` control from a file |
| `capture.rs` | `--capture` screenshots |
| `icon.rs` | Dock icon (macOS) |
| `palette.rs` | Shared colors |
| `heft.rs` | Weapon weight, shared by kick, shake, muzzle light and report |
| `intro.rs`, `intro/cinema.rs` | [Opening film](../presentation/intro.md) and hold-to-skip |
| `render.rs` | [Retro renderer](../presentation/rendering.md) setup |
| `render/textures.rs`, `geometry.rs`, `skins.rs` | Procedural textures, mesh builder, monster paint |
| `render/world.rs`, `world/level.rs`, `theme.rs`, `fixtures.rs`, `scenery.rs` | Arena and level geometry, lighting, region looks, moving parts and backdrop |
| `render/model.rs`, `monsters.rs`, `monsters/species.rs`, `vanguards.rs` | [Models and animation](../presentation/models-and-animation.md) |
| `render/actors.rs`, `props.rs`, `arms.rs` | Monsters, projectiles and warnings; prop shapes; what weapons leave in the world |
| `render/viewmodel.rs`, `guns.rs`, `guns/arsenal.rs`, `guns/frames.rs` | The held weapon and weapon models |
| `render/fx.rs` | [Effects](../presentation/effects.md) and camera feedback |
| `audio.rs`, `audio/synth.rs`, `mixer.rs`, `music.rs` | [Sound effects](../presentation/sound-effects.md), mixer and [music](../presentation/music.md) |
| `ui.rs`, `ui/widgets.rs`, `logo.rs` | [Interface](../presentation/ui-and-hud.md) setup, shared controls, wordmark |
| `ui/hud.rs`, `face.rs`, `mission.rs`, `captions.rs`, `intro.rs` | HUD, portrait, mission readouts, speech and intro overlays |
| `ui/menus.rs`, `settings_panel.rs`, `saves.rs` | Menus, settings and the save list |
| `ui/stations.rs`, `stations/bench.rs`, `stations/table.rs` | Base station panels, workbench and mission table |

## The boundary

A front end writes `PlayerInput`, runs `SimTick` and reads components, resources
and events. The simulation never renders, plays sound or reads a device. See
[simulation](simulation.md) for the tick order.

## The app frame

| When | What runs |
| --- | --- |
| `PreStartup` | The renderer's textures and targets are set up |
| `PostStartup` | The player is put in the base |
| `PreUpdate` | Mouse look and the button latch, in game only |
| `FixedUpdate` (60 Hz) | `controls::simulate` fills `PlayerInput` and runs `SimTick`, in game only |
| `Update` | Screen changes, campaign, camera, actors, effects, view model, audio |
| `PostUpdate` | The material mood (lighting) is applied |
| `EguiPrimaryContextPass` | Menus and HUD draw over the scene |

With `--capture` or `--drive` there is no window; the app loops at 60 Hz and
renders into an image.

## Screens

`Screen` is one of `MainMenu`, `Intro`, `InGame`, `Paused`, `Settings`,
`GameOver`, `Station`, `Debrief` or `Saves`. Code asks for a change by writing an
`Intent`; `transition` decides whether it is allowed.

| From | Intent | To |
| --- | --- | --- |
| Main menu | `Play` | Intro if unseen, otherwise In game |
| Main menu | `NewWar` | Intro |
| Main menu | `Quit` | Exit |
| Main menu, Paused | `OpenSettings`, `OpenSaves` | Settings, Saves |
| Settings, Saves | `Back` | Where it was opened from |
| Saves | `Loaded` | Intro if unseen, otherwise In game |
| Intro | `IntroDone`, `Arrived` | In game |
| In game | `Pause` | Paused |
| In game | `Died` | Game over |
| In game | `UseStation` | Station |
| In game | `Extracted` | Debrief |
| In game, Station | `Deploy` | In game, on a mission |
| Station | `Practice` | In game, in the Pit |
| Station | `Back` | In game |
| Paused | `Resume` | In game |
| Paused, Game over | `Restart` | In game |
| Paused, Game over | `MainMenu` | Main menu |
| Debrief | `Back` | In game |

One transition happens per frame. `Arrived` received in game only marks the
arrival as seen and saves. Game over ignores input for `DEATH_FREEZE` (0.8 s).
