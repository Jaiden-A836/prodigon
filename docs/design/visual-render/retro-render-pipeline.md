# Prodigon – Visual & Render Specification

## 1. Core Architecture & Perspective

### Perspective
True 3D first-person only.  
Orthographic, top-down, isometric, or pure 2D views are rejected. The design relies on physical spatial awareness, accurate sightlines, and precise gun-bash hitboxes that only a perspective camera can provide.

### Engine Topology
Decoupled Entity-Component-System (ECS).  
- Simulation (game state, enemy logic, arena ownership, director signals, plating regeneration timers) exists as pure data.  
- Rendering pipeline is completely isolated.  
- It must be possible to run the entire game simulation headless or with a null renderer for testing and netcode validation.

This separation is required because the visual style deliberately uses non-standard, non-PBR techniques that would otherwise pollute the simulation layer.

## 2. Retro-Rendering Pipeline (Quake 1 Aesthetic)

The visual target is the software-rendered look of early 3D shooters, achieved through deliberate modern techniques rather than actual software rasterization.

### Shading Model
Physically Based Rendering (PBR) is **bypassed**. Custom shaders implement the following:

#### Nearest-Neighbor Filtering
- Bilinear / trilinear filtering is disabled on all textures.  
- Result: crisp, pixelated texture appearance even when the camera is close.  
- Mip-mapping may still be used for distant geometry, but the filter remains nearest-neighbor.

#### Affine Texture Mapping
- Perspective-correct texture division is omitted in screen space.  
- Textures warp and shimmer across polygons as the camera moves—this is intentional.  
- The effect is strongest on large floor and wall surfaces and should feel like classic software renderers.

#### Vertex Jitter
- Model vertices are snapped to a coarse grid every frame (or every few frames).  
- Replicates the geometric instability of low-precision software rasterizers.  
- Intensity is tunable; it should be noticeable but not nauseating. Exposed as a Quality setting so players can disable it if desired.

### Implementation Guidance
- All three techniques can be implemented in a single custom vertex + fragment shader pair.  
- The simulation continues to use full floating-point precision; only the final rendered output is degraded.  
- UI and critical interactive elements may optionally use a cleaner filter so that readability is never compromised.

## 3. Lighting & Atmosphere

### Baked Vertex Lighting
- Zero dynamic lights at runtime.  
- All light, shadow, and gradient information is painted directly into the vertex colors of the models and level geometry.  
- This produces a stable, high-contrast look and removes any runtime lighting cost.

### Visual Tone
- Oppressive, industrial, high-contrast.  
- Strong ambient-occlusion feel achieved through baked vertex colors rather than runtime SSAO or similar.  
- Spaces should feel heavy and unmaintained.

## 4. Color Palette

### Base Foundation
Desaturated ramp of:
- Slate grays  
- Rusted browns  
- Dark ochres  

These colors emulate unmaintained machinery, concrete, and industrial decay.

### Mid-Tone Ramps
Tone steps are intentionally compressed.  
This preserves spatial depth and geometric readability without relying on dynamic highlights or specular response.

### Accent Hues
Strict limitation to **one or two** desaturated interactive accents, for example:
- Degraded sulfur yellow → objectives / interactables / Core Relay alerts  
- Oxidized copper → hazard indicators / Plating buffer feedback  

Accent colors exist purely for gameplay utility. They must never break the oppressive industrial atmosphere or become pure, high-saturation signals.

## Design Rationale (Preserved)

The entire visual system exists to support the combat readability goals of the AI and control systems. High-contrast geometry, clear silhouettes, and limited accent colors ensure that telegraphs, recovery windows, and spatial threats remain legible even when the screen is filled with fodder and particle effects. The same visual language is carried into the Main Menu live camera, the title logo treatments, and the intro sequence.

---

## As Built

What the current game does. The text above is the original intent.

Nearest filtering, affine mapping, vertex jitter (can be turned off) and baked
vertex light are in, rendered to a low-resolution target. Differences from the
spec:

- Up to four short dynamic lights are used for muzzle flashes, explosions and
  teleports, where the spec asks for none.
- Fire, blood and power use bright accents beyond the two listed, following the
  [style guide](../../quake-style-guide.md).

Details: [rendering](../../presentation/rendering.md).
