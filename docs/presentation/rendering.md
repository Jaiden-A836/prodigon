# Rendering

How the retro image is produced. Rendering reads the simulation and never writes
it. Code: `crates/prodigon/src/render.rs` and `render/`. Related:
[models and animation](models-and-animation.md), [effects](effects.md),
[UI and HUD](ui-and-hud.md), [style guide](../quake-style-guide.md).

## Pipeline

```text
simulation ──> world camera ──> low-resolution image ──> egui backdrop (nearest)
                                                          └─> HUD and menus on top
```

| Setting | Value |
|---|---|
| Scene height | 300 lines |
| Scene width | follows the window aspect, clamped to 360..1600 |
| Upscale filter | nearest |
| Anti-aliasing, tonemapping, deband dither | off |
| Near / far plane | 0.02 / 120 |
| Field of view | horizontal setting (default 90), multiplied by 0.4 when zoomed, clamped to 20..130 |
| Offscreen capture size | 1280 x 720 |

The near plane is close so the held weapon is never clipped. In a run, the camera
interpolates between fixed simulation ticks, eases between standing and crouch
eye height, and adds the [camera feel](effects.md#camera-feel). Behind the main
menu it pans slowly around the idle room. The [intro](intro.md) flies its own
camera.

## The retro material

Everything in the world uses one material, `RetroMaterial`, with one shader,
`render/retro.wesl`. It has no engine lighting, prepass or shadows, and culling is
off so flat rings and telegraphs show from both sides. It is blended only when
its tint is see-through (water).

| Stage | Behaviour |
|---|---|
| Vertex snap | Clip-space positions snap to a grid of one scene pixel (the jitter setting) |
| Affine UVs | UVs interpolate linearly in screen space, without perspective correction |
| Ripple | When `warp` is set, UVs are bent by two sine waves (liquids) |
| Cut-out | Texels with alpha under 0.5 are discarded |
| Light | Vertex colour, plus torchlight scaled by vertex alpha, plus up to 4 dynamic lights with quadratic falloff |
| Colour | texel x light x tint x brightness, plus glow |
| Desaturate | Mixes toward 0.65 of luminance (pause and death) |
| Banding | Quantised to 32 steps of the square root of each channel, like a palette |

The `Mood` resource holds the shared brightness, desaturation, torch colour and
lights, and is written into materials only where something changed.

| Screen | Brightness | Desaturation |
|---|---|---|
| Main menu | 0.9 | 0 |
| Intro | 1.0 | 0 |
| In game | 1.0 (0.45 during the Blackout mutator, until cleared) | 0 |
| Station, debrief | 0.7 | 0 |
| Paused | 0.55 (0.3 during Blackout) | 0.85 |
| Game over | 0.6 | 1.0 |
| Settings, saves | keeps whatever opened it | |

Changes ease at about 10 per second.

## Lighting

Light is baked into vertex colours when a level is built. Faces are split into
cells so the bake has enough vertices to show gradients.

| Source | Range | Strength | Colour |
|---|---|---|---|
| Ceiling lamps (caged lanterns on chains) | 17 in the arena, 15 in missions | 1.5 | the region's warm or cold |
| Core Relay terminal | 9 | 2.2 | sulfur |
| Each vent | 6 | 1.3 | copper |

The bake adds:

- a cold ambient floor of (0.11, 0.12, 0.15);
- a line-of-sight test per light, leaving 15% through cover;
- corner darkening, 13% for each of four sides with geometry within 1.3 units;
- torchlight (reach 7, capped at 1.3) stored in vertex alpha.

A mission's condition tints or dims every lamp, and a ruler that fights in the
dark turns them down to 0.45.

Torches flicker with the string `mmnmmommommnonmmonqnmmo`, read at 10 characters
per second, so the flicker costs no rebake.

Monsters are lit by sampling the arena at their feet (ambient 0.4, lights that
have line of sight, capped at 1.5) each time their pose is rebuilt.

Muzzle flashes, explosions and teleports add short dynamic lights. Only the four
that matter most (radius minus half the distance to the camera) are sent to the
shader.

## Level geometry

Mission levels are built from the tile map in chunks of 10 x 10 tiles
(`render/world/level.rs`), each lit only by what is near.

| Part | Look |
|---|---|
| Floors, walls, pillars, platforms | the region's textures; raised floors keep the floor texture on top |
| Ceilings | Plate, darkened to 45%; every other large hall is open to a cloudy sky |
| Trim | Plate skirting and Rust cornices on full walls |
| Stairs | a half-tile tread 0.4 high in the platform texture, with a rust nosing; platform ledges get the same nosing |
| Walkways | Rust decks |
| Pools | the region's liquid, rippling and bright, inside a hazard rim |
| Water | see below |
| Torch brackets | Grime; flames are particles |

The arena is built from its blocks instead: concrete floor, plate ceiling at 7.5,
four rust beams, vent grates and the relay console. The console screen blinks and
a copper pulse runs down its 16-segment conduit once the sector is cleared (the
base has a slipgate instead). 220 dust motes drift around the player, hidden
within 2.5 units of the eye.

`render/world/fixtures.rs` adds doors, gates, stations and other things that move
or light up. `world/scenery.rs` hangs gears, pistons, chains, fans, breathing
wall patches, iron veins, watching eyes and camps, chosen by region.

### Water and splashes

Water is a see-through sheet at the surface height of each flooded tile, tinted
blue-green at 62% opacity and rippling. With the eye below it, the HUD washes the
view teal. Falling into water throws 34 blue-green particles up from the surface
and plays a splash.

### Regions

| Region | Floor / walls | Liquid | Light |
|---|---|---|---|
| Foundry | Concrete / Stone | Slag | warm amber, cool grey-blue |
| Pumpworks | Grate / Moss | Water | sickly green |
| Cold Store | Frost / Frost | Water | hard blue |
| Undercroft | Ashlar / Ashlar | Murk | old blood red |
| Cathedral | Ashlar / Stone | Murk | gold |
| Ash Fields | Ash / Rust | Slag | red |
| Hospital | Tile / Tile | Murk | pale green |

A level without a region name uses the Foundry look.

## Textures

All textures are generated at startup; no image files are loaded.

| Set | Size | Code |
|---|---|---|
| 19 surfaces (Flat, Concrete, Plate, Rust, Crate, Grate, Hazard, Console, Grime, Stone, Slag, Moss, Frost, Ashlar, Water, Murk, Sky, Ash, Tile) | 64 x 64 | `render/textures.rs` |
| Monster skins, one per species | 128 x 128 | `render/skins.rs` |
| People, four looks | 128 x 128 | `render/vanguards.rs` |
| Weapons and arms, 4 x 4 cells | 128 x 128 | `render/guns.rs` |
| Decals, 2 x 2 cells | 64 x 64 | `render/fx.rs` |

Colours come from the restricted palette in `palette.rs`: slate, iron, black,
rust, ochre, sulfur (objectives and alerts), copper (hazards and plating), blood
(health damage), and the stone, parchment, bronze, gold and bone of the
interface.

## Quality settings

| Setting | Options | Default |
|---|---|---|
| Display mode | windowed, fullscreen (borderless) | windowed |
| Resolution (windowed) | 1280x720, 1600x900, 1920x1080, 2560x1440, 3840x2160 | 1280x720 |
| Field of view | 60..120 | 90 |
| V-Sync | on, off | on |
| Vertex jitter | on, off | on |

The internal scene stays 300 lines tall at every resolution.

## Checking the look

`cargo run --release -- --capture <dir>` renders screens offscreen and saves
PNGs. See [testing](../engineering/testing.md).
