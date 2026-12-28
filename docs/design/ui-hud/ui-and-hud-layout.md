# UI and HUD Layout Specification

*Note: All text labels, numbers, and wording shown in the wireframes below are placeholders strictly for layout, spacing, and visual hierarchy reference.*

## 1. Design Philosophy

- **Industrial Minimalism**  
  Inspired by classic Quake 1 aesthetics (heavy bolted iron frames, chunky monospace readouts, stark high contrast) modernized to keep the center of the screen open for strafe-dancing and spatial awareness.

- **Mouse-First Navigation**  
  All menus prioritize standard cursor interaction (hover highlights, clickable buttons, sliders, and toggles) with keyboard shortcuts (Enter, Escape, R) serving strictly as optional conveniences.

- **Zero Clutter**  
  No ammo counters, no bloated stat breakdowns, and no redundant sub-menus. Every element on screen serves an immediate mechanical purpose.

---

## 2. In-Game HUD

Splits the classic full-width bottom status bar into compact, corner-anchored blocks so sightlines near the player's feet remain clear.

```
+------------------------------------------------------------------------+
| [SECTOR: 04]                                    [MUTATOR: PLACEHOLDER] |
|                                                                        |
|                                                                        |
|                                                                        |
|                                                                        |
|                                  +                                     |
|                               (reticle)                                |
|                                                                        |
|                                                                        |
|                                                                        |
|                                                                        |
| +--------------------+                        +----------------------+ |
| | [===] PLATING  25  |                        | [1]   [2]*   [3]     | |
| | [##########]  100  |                        |  GRENADE: [READY]    | |
| +--------------------+                        +----------------------+ |
+------------------------------------------------------------------------+
```

- **Top Left:** Current sector/tier counter.  
- **Top Right:** Active global mutator tag (hidden if no mutator is active).  
- **Center:** Minimalist crosshair reticle. Flashes or expands slightly when a Duelist or Anchor is within gun-bash execution range.  
- **Bottom Left:** Stacked survivability block—thin segmented Plating buffer bar directly above the primary Health bar and numeric value.  
- **Bottom Right:** Static 3-weapon slot icons (active slot highlighted) paired with the timed grenade cooldown status. No ammo counter.

---

## 3. Main Menu

Left-aligned button stack over a live, slowly panning 3D camera inside an idle, dimly lit industrial room node (baked lighting, drifting dust/shadows).

```
+------------------------------------------------------------------------+
|                                                                        |
|   +-------------------------------+        (live 3D camera pan over    |
|   |        [ TITLE / LOGO ]       |         an idle industrial room    |
|   +-------------------------------+         node with subtle dust      |
|                                             or drifting shadows)       |
|   +-----------------------+                                            |
|   | > [ START / PLAY ]    |                                            |
|   +-----------------------+                                            |
|   |   [ SETTINGS ]        |                                            |
|   +-----------------------+                                            |
|   |   [ EXIT / QUIT ]     |                                            |
|   +-----------------------+                                            |
|                                                                        |
|                                                            [v0.x.x]    |
+------------------------------------------------------------------------+
```

- Hovering over a button with the mouse lights up the border and shifts the left indicator `>`.

---

## 4. Paused Overlay

Freezes the exact combat frame beneath a dark, desaturated tint and centers a single bolted steel panel.

```
+------------------------------------------------------------------------+
| ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~ |
| ~~~~~~~~~~~~~~~ (frozen, darkened in-game arena frame) ~~~~~~~~~~~~~~~ |
| ~~~~~~~~~~~~~~~~~ +--------------------------------+ ~~~~~~~~~~~~~~~~~ |
| ~~~~~~~~~~~~~~~~~ |           [ PAUSED ]           | ~~~~~~~~~~~~~~~~~ |
| ~~~~~~~~~~~~~~~~~ | ------------------------------ | ~~~~~~~~~~~~~~~~~ |
| ~~~~~~~~~~~~~~~~~ |       [ RESUME ]               | ~~~~~~~~~~~~~~~~~ |
| ~~~~~~~~~~~~~~~~~ |       [ RESTART ]              | ~~~~~~~~~~~~~~~~~ |
| ~~~~~~~~~~~~~~~~~ |       [ SETTINGS ]             | ~~~~~~~~~~~~~~~~~ |
| ~~~~~~~~~~~~~~~~~ |       [ MAIN MENU ]            | ~~~~~~~~~~~~~~~~~ |
| ~~~~~~~~~~~~~~~~~ +--------------------------------+ ~~~~~~~~~~~~~~~~~ |
| ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~ |
+------------------------------------------------------------------------+
```

---

## 5. Game Over (Death Splash Screen)

Acts as an ultra-fast, high-impact transition screen directly over the desaturated frozen death frame. Stripped to essentials: centered retro skull icon, kill count, and two buttons.

```
+------------------------------------------------------------------------+
|                  (desaturated frozen death frame)                      |
|                                                                        |
|                              .------.                                  |
|                             /        \                                 |
|                            |  ()  ()  |                                |
|                             \   /\   /                                 |
|                              | |__| |                                  |
|                              `------'                                  |
|                                                                        |
|                            [ KILLS: 38 ]                               |
|                                                                        |
|                   [ RETRY ]          [ MAIN MENU ]                     |
|                                                                        |
+------------------------------------------------------------------------+
```

---

## 6. Settings Menu (3-Tab Shared Frame)

Reuses a single centered panel regardless of whether it is opened from the Main Menu or the Pause Menu. Top tabs switch views instantly via mouse click.

### 6A. Audio Tab

```
+------------------------------------------------------------------------+
|            (inherits Main Menu pan or frozen arena frame)              |
|       +--------------------------------------------------------+       |
|       | > [ AUDIO ] |   [ QUALITY ]   |   [ CONTROLS ]         |       |
|       | ------------------------------------------------------ |       |
|       |                                                        |       |
|       |  MASTER VOLUME    [========|------]   60%              |       |
|       |  SFX / COMBAT     [==========|----]   75%              |       |
|       |  AMBIENT HUM      [====|----------]   30%              |       |
|       |                                                        |       |
|       |  MUTE AUDIO       [ OFF ]                              |       |
|       |                                                        |       |
|       | ------------------------------------------------------ |       |
|       | [ BACK / ESC ]                          [ APPLY / OK ] |       |
|       +--------------------------------------------------------+       |
+------------------------------------------------------------------------+
```

### 6B. Quality Tab

```
+------------------------------------------------------------------------+
|            (inherits Main Menu pan or frozen arena frame)              |
|       +--------------------------------------------------------+       |
|       |   [ AUDIO ]   | > [ QUALITY ] |   [ CONTROLS ]         |       |
|       | ------------------------------------------------------ |       |
|       |                                                        |       |
|       |  DISPLAY MODE     < FULLSCREEN >                       |       |
|       |  RESOLUTION       < 1920 x 1080 >                      |       |
|       |  FIELD OF VIEW    [=========|-----]   90               |       |
|       |  V-SYNC           [ ON  ]                              |       |
|       |  VERTEX JITTER    [ ON  ]                              |       |
|       |                                                        |       |
|       | ------------------------------------------------------ |       |
|       | [ BACK / ESC ]                          [ APPLY / OK ] |       |
|       +--------------------------------------------------------+       |
+------------------------------------------------------------------------+
```

### 6C. Controls Tab

```
+------------------------------------------------------------------------+
|            (inherits Main Menu pan or frozen arena frame)              |
|       +--------------------------------------------------------+       |
|       |   [ AUDIO ]   |   [ QUALITY ]   | > [ CONTROLS ]       |       |
|       | ------------------------------------------------------ |       |
|       |                                                        |       |
|       |  MOUSE SENS       [=======|-------]   1.25             |       |
|       |                                                        |       |
|       |  MOVE FWD    [ W ]            PRIMARY FIRE   [ LMB ]   |       |
|       |  MOVE BACK   [ S ]            SECONDARY      [ RMB ]   |       |
|       |  STRAFE L/R  [ A / D ]        GUN-BASH       [ F   ]   |       |
|       |  SPRINT      [ SHIFT ]        GRENADE        [ Q   ]   |       |
|       |  JUMP        [ SPACE ]        INTERACT       [ E   ]   |       |
|       |  CROUCH      [ CTRL  ]        WEAPONS        [1/2/3]   |       |
|       |                                                        |       |
|       | ------------------------------------------------------ |       |
|       | [ BACK / ESC ]    [ RESET DEFAULTS ]    [ APPLY / OK ] |       |
|       +--------------------------------------------------------+       |
+------------------------------------------------------------------------+
```

## 7. Additional Implementation Notes

- All panels use the same visual language: bolted iron frames, high-contrast monospace readouts, desaturated slate / rust palette.  
- Hover states should be immediate and high-contrast (bright border + indicator shift).  
- The Plating bar uses the oxidized-copper accent color for both fill and regeneration feedback.  
- Reticle expansion on gun-bash range is a subtle, non-distracting cue only.

---

## As Built

What the current game does. The text above is the original intent.

The HUD is a full-width bottom status bar with health, plating, the Vanguard's
helmet portrait, four weapon slots and the grenade, instead of two corner
blocks. In the Pit, sector, mutator and score sit in the top corners; missions
add objectives and a map. The reticle opens when an execution is in bash reach.
The music slider is labelled **Music**. See
[UI and HUD](../../presentation/ui-and-hud.md).
