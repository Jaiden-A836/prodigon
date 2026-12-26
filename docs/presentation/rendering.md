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

The near plane is close so the held weapon is never clipped. While playing, the
camera interpolates between fixed simulation ticks, eases between standing and
crouch eye height, and adds the [camera feel](effects.md#camera-feel). Behind the
menus it pans slowly around the idle room.

## The retro material

Everything in the world uses one material, `RetroMaterial`, with one shader,
`render/retro.wesl`. It has no engine lighting, prepass or shadows, and culling is
off so flat rings and telegraphs show from both sides.

| Stage | Behaviour |
|---|---|
| Vertex snap | Clip-space positions snap to a grid of one scene pixel (the jitter setting) |
| Affine UVs | UVs interpolate linearly in screen space, without perspective correction |
| Ripple | When `warp` is set, UVs are bent by two sine waves (slag) |
| Cut-out | Texels with alpha under 0.5 are discarded |
| Light | Vertex colour, plus torchlight scaled by vertex alpha, plus up to 4 dynamic lights with quadratic falloff |
| Colour | texel x light x tint x brightness, plus glow |
| Desaturate | Mixes toward 0.65 of luminance (pause and death) |
| Banding | Quantised to 32 steps of the square root of each channel, like a palette |

### Parameters

| Field | Meaning |
|---|---|
| `tint`, `glow` | Per-material multiply and add |
| `jitter` | Snap cell in scene pixels; 0 disables |
| `desaturate`, `brightness` | Screen mood, shared |
| `warp` | Liquid ripple time; 0 is still |
| `torch` | Torch colour; `w` is 0 for anything that is not level geometry |
| `lights` | Four pairs of (position, radius) and colour |

The `Mood` resource holds the shared values and is written into every material
each frame, only where something changed.

| Screen | Brightness | Desaturation |
|---|---|---|
| Main menu | 0.9 | 0 |
| Intro | driven by the [intro clock](ui-and-hud.md#intro) | 0 |
| In game | 1.0 (0.45 during the Blackout mutator) | 0 |
| Paused | 0.55 (0.3 during Blackout) | 0.85 |
| Game over | 0.6 | 1.0 |
| Settings | keeps whatever opened it | |

Changes ease at about 10 per second.

## Lighting

Light is baked into vertex colours when an arena is built. Faces are split into
cells of about one unit so the bake has enough vertices to show gradients.

| Source | Height | Range | Strength | Colour |
|---|---|---|---|---|
| Six ceiling lamps | 5.8 | 17 | 1.5 | alternating warm and cold |
| Core Relay terminal | 2.0 above it | 9 | 2.2 | sulfur |
| Each vent | 0.6 | 6 | 1.3 | copper |

The bake adds:

- a cold ambient floor of (0.11, 0.12, 0.15);
- a line-of-sight test per light, leaving 15% through cover;
- corner darkening, 13% for each of four sides with geometry within 1.3 units;
- torchlight (reach 7, capped at 1.3) stored in vertex alpha.

Torches flicker in the shader with the string `mmnmmommommnonmmonqnmmo`, read at
10 characters per second, so the flicker costs no rebake.

Monsters are lit by sampling the arena at their feet (ambient 0.4, lights that
have line of sight, capped at 1.5) each time their pose is rebuilt.

Muzzle flashes, explosions and teleports add short dynamic lights. Only the four
that matter most (radius minus half the distance to the camera) are sent to the
shader.

## Level geometry

`world.rs` rebuilds the arena when it changes. Ceiling height is 7.5.

| Part | Texture |
|---|---|
| Floor | Concrete |
| Ceiling (darkened to 45%) | Plate |
| Walls, with an iron skirting and a rust cornice on tall blocks | Stone |
| Pillars and ceiling beams | Rust |
| Crates | Crate |
| Platforms | Grate |
| Slag pools, with a hazard rim | Slag, rippling and self-lit |
| Torch brackets | Grime |
| Relay console, screen and 16-segment conduit | Plate, Console, Grime |

The terminal screen blinks and a copper pulse runs down the conduit once the
sector is cleared. 220 dust motes drift through the room.

## Textures

All textures are generated at startup from value hashes and Perlin noise; no image
files are loaded.

| Set | Size | Code |
|---|---|---|
| Surfaces (Flat, Concrete, Plate, Rust, Crate, Grate, Hazard, Console, Grime, Stone, Slag) | 64 x 64 | `render/textures.rs` |
| Monster skins, one per kind, 4 x 4 cells | 128 x 128 | `render/skins.rs` |
| Weapons and arms, 4 x 4 cells | 128 x 128 | `render/guns.rs` |
| Decals, 2 x 2 cells | 64 x 64 | `render/fx.rs` |

Colours come from the restricted palette in `palette.rs`: slate, iron, black,
rust, ochre, sulfur (objectives and alerts), copper (hazards and plating), blood
(health damage) and bone.

## Quality settings

| Setting | Options | Default |
|---|---|---|
| Display mode | windowed, borderless, fullscreen | windowed |
| Resolution (windowed) | 1280x720, 1600x900, 1920x1080, 2560x1440, 3840x2160 | 1280x720 |
| Field of view | 60..120 | 90 |
| V-Sync | on, off | on |
| Vertex jitter | on, off | on |

The internal scene stays 300 lines tall at every resolution.

## Checking the look

`cargo run --release -- --capture <dir>` renders each screen offscreen and saves a
PNG. The directory must exist. See [testing](../engineering/testing.md).
