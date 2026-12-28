# Prodigon: Title & Logo Design Specification

## 1. Design Philosophy

- **Purpose:** Primary visual identity for the Main Menu and optional game intro sequence.  
- **Name:** Official title is **PRODIGON**.  
- **Aesthetic Goal:** Replicates the feel of heavy, chiseled 1990s Quake-era bitmap logos (riveted iron, weathered slate, hard beveled edges) rendered at low pixel density.  
- **Readability:** Bold, angular silhouettes that hold up cleanly against a moving 3D industrial background without relying on bright neon colors or modern smooth vector curves.  
- **Clean Composition:** Strictly the title mark itself—no taglines, subtitles, or decorative sector text embedded in the logo.

## 2. Pixel-to-ASCII Translation Key

Each ASCII density tier represents how the final pixel/bitmap texture should be shaded in-game:

- Solid / High-Density Blocks `█`, `▓`, `#` → Primary raised face of the lettering (desaturated slate gray / cold steel).  
- Mid-Density / Shading `▒`, `=`, `/` → Hard bevels, top-left highlights, or recessed iron trim.  
- Low-Density / Drop Shadow `░`, `.`, `:` → Cast shadows, bottom-right depth, or atmospheric decay.  
- Edges & Outlines `_`, `|`, `\`, `/`, `╔`, `═`, `╝` → Crisp 1-pixel hard borders to guarantee contrast over dark backgrounds.

---

## 3. Title Design Variants

### VARIANT A: HEAVY BEVELED BLOCK (CLASSIC QUAKE 1 IRON)

- **Concept & Geometry:** Thick, monolithic block lettering inspired by riveted 1990s software-rendered UI plates. Every letter sits on a rigid horizontal baseline with uniform stroke weight, flat-topped serifs, and sharp 90-degree corners.  
- **Lighting & Depth:** Top and left inner edges are treated as a bright bevel catch-light (cold iron highlight), while the bottom and right outer borders drop down into a thick, crushed-black outline to simulate physical extrusion.  
- **In-Game Role:** Best suited for a static, imposing Main Menu lockup anchored at the top-left over the live panning 3D industrial room.

```
    ██████╗  ██████╗   ██████╗  ██████╗  ██╗  ██████╗   ██████╗  ███╗   ██╗
    ██╔══██╗ ██╔══██╗ ██╔═══██╗ ██╔══██╗ ██║ ██╔════╝  ██╔═══██╗ ████╗  ██║
    ██████╔╝ ██████╔╝ ██║   ██║ ██║  ██║ ██║ ██║  ███╗ ██║   ██║ ██╔██╗ ██║
    ██╔═══╝  ██╔══██╗ ██║   ██║ ██║  ██║ ██║ ██║   ██║ ██║   ██║ ██║╚██╗██║
    ██║      ██║  ██║ ╚██████╔╝ ██████╔╝ ██║ ╚██████╔╝ ╚██████╔╝ ██║ ╚████║
    ╚═╝      ╚═╝  ╚═╝  ╚═════╝  ╚═════╝  ╚═╝  ╚═════╝   ╚═════╝  ╚═╝  ╚═══╝
```

### VARIANT B: CHISELED SLANT (KINETIC / EXTRUDED)

- **Concept & Geometry:** Built from angled diagonal strokes and hard-cut corners that lean subtly into the space around them, reminiscent of heavy machinery stencils and stamped metal plates. Less blocky than Variant A, giving it a slightly faster, more aggressive arcade silhouette.  
- **Lighting & Depth:** Uses clean 1-pixel outline edges so the interior of each letter stays visually hollow and lightweight. In the final bitmap, this interior would hold a dark brushed-steel gradient with high-contrast specular edges along the angled cuts.  
- **In-Game Role:** Ideal for players who want the title to feel kinetic and razor-sharp rather than slow and monumental.

```
      ____     ____     ____     ____     ____    ______    ____     _   __
     / __ \   / __ \   / __ \   / __ \   /  _/   / ____/   / __ \   / | / /
    / /_/ /  / /_/ /  / / / /  / / / /   / /    / / __    / / / /  /  |/ / 
   / ____/  / _, _/  / /_/ /  / /_/ /  _/ /    / /_/ /   / /_/ /  / /|  /  
  /_/      /_/ |_|   \____/   \____/  /___/    \____/    \____/  /_/ |_/   
```

### VARIANT C: CORRODED / DITHERED BITMAP (DECAYED MEGSTRUCTURE)

- **Concept & Geometry:** Shares the sturdy proportions of Variant A, but the surface texture breaks apart from top to bottom. This directly mirrors 256-color/16-bit dithering techniques where hardware couldn't render smooth gradients.  
- **Lighting & Depth:** The top half represents solid, pitted iron `▓`. Moving downward, the surface erodes into lighter checkerboard dithering `░`, representing rust, grime, and baked ambient occlusion clinging to the lower half of the letters before fading into a soft pixelated drop shadow.  
- **In-Game Role:** Best fit if you want the logo itself to look physically weathered and embedded in the decaying megastructure world.

```
    ▓▓▓▓▓▓▒  ▓▓▓▓▓▓▒   ▒▓▓▓▓▒   ▓▓▓▓▓▓▒  ▓▓   ▒▓▓▓▓▓▓  ▒▓▓▓▓▒   ▓▓▓   ▓▓
    ▓▓░░░▓▓  ▓▓░░░▓▓  ▓▓░░░░▓▓  ▓▓░░░▓▓  ▓▓  ▓▓░░░░░░  ▓▓░░░░▓▓  ▓▓▓▓  ▓▓
    ▓▓▓▓▓▓▒  ▓▓▓▓▓▓▒  ▓▓    ▓▓  ▓▓   ▓▓  ▓▓  ▓▓  ▓▓▓   ▓▓    ▓▓  ▓▓░▓▓ ▓▓
    ▓▓░░░░░  ▓▓░░▓▓   ▓▓░░░░▓▓  ▓▓░░░▓▓  ▓▓  ▓▓░░░▓▓   ▓▓░░░░▓▓  ▓▓ ░▓▓▓▓
    ▓▓       ▓▓  ░▓▓   ▒▓▓▓▓▒   ▓▓▓▓▓▓▒  ▓▓   ▒▓▓▓▓▓    ▒▓▓▓▓▒   ▓▓   ▓▓▓
    ░░       ░░   ░░   ░░░░░░   ░░░░░░   ░░   ░░░░░░    ░░░░░░   ░░   ░░░
```

### VARIANT D: HEAVY FRAMED PLATE (BOLTED GUI PLAQUE)

- **Concept & Geometry:** Places compact, punchy pixel-block lettering directly inside a rigid rectangular steel header frame. The straight border isolates the wordmark completely from whatever geometry happens to be passing behind it.  
- **Lighting & Depth:** Functions as a physical diegetic UI plaque—dark recessed plate background inside, sharp 1-pixel beveled steel frame around the perimeter, and solid bright slate-gray typography stamped in the center.  
- **In-Game Role:** Useful if the moving 3D Main Menu camera has busy, high-contrast beams behind the logo that might otherwise hurt readability, or as an intro splash graphic that slams down like a blast door.

```
  +----------------------------------------------------------------------+
  |                                                                      |
  |  #####   #####    ####   #####   ##   #####    ####   ##   ##        |
  |  ##  ##  ##  ##  ##  ##  ##  ##  ##  ##       ##  ##  ###  ##        |
  |  #####   #####   ##  ##  ##  ##  ##  ## ###   ##  ##  ## # ##        |
  |  ##      ##  ##  ##  ##  ##  ##  ##  ##  ##   ##  ##  ##  ###        |
  |  ##      ##  ##   ####   #####   ##   #####    ####   ##   ##        |
  |                                                                      |
  +----------------------------------------------------------------------+
```

### VARIANT E: DEEP DROP-SHADOW (LOW-RES RETRO CONSOLE)

- **Concept & Geometry:** Designed specifically for low-resolution rendering where thin internal details blur together. Uses wide, unmistakable letter openings and minimal interior lines.  
- **Lighting & Depth:** Relying heavily on a stepped, offset bottom shadow layer pushes the foreground lettering sharply off the screen without needing soft modern Gaussian blur.  
- **In-Game Role:** Ensures the title stays crisp and instantly legible if scaled down or displayed on lower-resolution window settings.

```
    ____   ____    ___    ____   ___   ____    ___    _   _ 
   |  _ \ |  _ \  / _ \  |  _ \ |_ _| / ___|  / _ \  | \ | |
   | |_) || |_) || | | | | | | | | | | |  _  | | | | |  \| |
   |  __/ |  _ < | |_| | | |_| | | | | |_| | | |_| | | |\  |
   |_|    |_| \_\ \___/  |____/ |___| \____|  \___/  |_| \_|
   .........................................................
```

---

## 4. Final Rendering & Implementation Notes

- **Texture Filtering:** Export as a crisp bitmap texture with nearest-neighbor filtering enabled to preserve jagged pixel edges.  
- **Color Treatment:** Apply desaturated slate gray to the front face, rusted brown/dark ochre inside the bevels and pitting, and pure crushed black/charcoal for the drop shadow.  
- **Main Menu Placement:** Anchored above the left-aligned button stack, allowing the live 3D camera pan to remain unobstructed on the right half of the screen.  
- **Intro Usage (Optional):** Slam the title onto a black screen paired with a single heavy metallic impact sound before crossfading directly into the live Main Menu camera.  
- **Recommended Primary:** Variant A or Variant D for maximum Quake-era weight and readability against the live industrial background.

---

## As Built

What the current game does. The text above is the original intent.

The title is the beveled block lettering (Variant A), drawn in code as a bitmap
in the main menu and intro. See [UI and HUD](../../presentation/ui-and-hud.md).
