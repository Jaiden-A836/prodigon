# Prodigon: Intro Sequence Specification (≈20 Seconds)

## 1. Playback & Skip Behavior

- **Trigger Condition:** Plays automatically on New Game starts only.  
- **Frequency:** Plays once per save/new game. Normal restarts, deaths, and reloads skip straight into gameplay.  
- **Full Reset:** If the player deletes/resets their save or starts a completely new game, the intro plays again.  
- **Skip Mechanic:** Skippable at any time by holding down Spacebar, Left Click, or Left Shift (hold-to-skip prevents accidental skips while remaining fast and responsive). A minimal corner indicator `[HOLD TO SKIP]` appears only while input is held.

## 2. Design Philosophy (Solo-Friendly Scope)

- **Total Runtime:** ≈20 seconds.  
- **Production Simplicity:** No complex character rigging, animated cutscenes, or lip-syncing. Built entirely using static room geometry, simple camera interpolation (zoom/pan), light/emissive toggles, and sound design.  
- **Story Role:** Establishes the dead megastructure, the Core Relay objective, and the Vanguard’s reactivation purely through environment and audio—zero voiceover or text dumps.  
- **Continuity:** Matches the Quake 1 industrial aesthetic (desaturated slate grays, rusted browns, baked vertex shadows, sulfur-yellow and oxidized-copper accents).

---

## 3. Scene-by-Scene Breakdown

### SCENE 1: [00:00 – 00:06] COLD BOOT (IN THE DARK)

```
+----------------------------------------------------------------------+
|  ..................................................................  |
|  ..................................................................  |
|                         .----------------.                           |
|                        |  [            ]  |  <-- dead Core Relay     |
|                        |  [   OFFLINE  ]  |      terminal in the     |
|                        |  [____________]  |      dark                |
|  ______________________|__________________|________________________  |
|                                                                      |
|                   (static camera slowly pushing in)                  |
+----------------------------------------------------------------------+
```

- **Visuals:** Fades in from pitch black inside a single, dimly lit industrial room node. The camera pushes slowly toward a dark, unpowered Core Relay terminal/console. Heavy baked shadows hide most of the room.  
- **Audio:** Total silence gives way to a low, hollow industrial hum and distant structural groaning.  
- **Dev Note:** Just one room node and a single straight-line camera dolly.

---

### SCENE 2: [00:06 – 00:12] SYSTEM REACTIVATION (THE RELAY & PLATING)

```
+----------------------------------------------------------------------+
|                        .----------------.                            |
|                       |  [///ALERT////]  |  <-- snaps to blinking    |
|                       |  [  POWER ON  ]  |      sulfur-yellow        |
|                       |  [____________]  |                           |
|                       '--------+-------'                             |
|                                |                                     |
|                   ============(o)============  <-- wall conduit      |
|                   (oxidized-copper pulse)          lights up         |
|  __________________________________________________________________  |
+----------------------------------------------------------------------+
```

- **Visuals:** The terminal snaps awake with a harsh blinking sulfur-yellow glow. A power conduit along the floor/wall lights up in oxidized-copper pulses, traveling away from the terminal directly toward the player’s camera position.  
- **Audio:** Sharp circuit-breaker clunk. Rising electric hum. A single harsh, two-tone alarm pulse echoing in the dark hall.  
- **Dev Note:** Achieved simply by swapping emissive textures/colors on a timer—zero complex animation required.

---

### SCENE 3: [00:12 – 00:16] VANGUARD AWAKENING (FIRST-PERSON EYES OPEN)

```
+----------------------------------------------------------------------+
|  ##################################################################  |
|  #                      (eyelid / visor slit)                     #  |
|  #                                                                #  |
|  #     [===] PLATING 25                       [1]   [2]   [3]     #  |
|  #     (HUD flickers online briefly in the player's actual view)  #  |
|  #                                                                #  |
|  ##################################################################  |
+----------------------------------------------------------------------+
```

- **Visuals:** Hard cut to the actual first-person player camera, angled slightly downward toward the floor/weapon frame. Two horizontal black bars part open (like a visor booting up or eyes snapping open). The Riveter sits in the bottom right. The oxidized-copper Plating indicator flickers online.  
- **Audio:** Sharp pneumatic hiss. Crisp metallic lock-in chime (same cue used when Plating finishes recharging in-game). One heavy, grounded breath.  
- **Dev Note:** Uses the real in-game player camera and weapon viewmodel. Zero extra assets.

---

### SCENE 4: [00:16 – 00:20] TITLE PLACEHOLDER SLAM & HANDOFF

```
+----------------------------------------------------------------------+
|                                                                      |
|                                                                      |
|                  +--------------------------------+                  |
|                  |    [ TITLE / LOGO ]            |                  |
|                  |   (PLACEHOLDER - SEE           |                  |
|                  |    TITLE DESIGN DOC)           |                  |
|                  +--------------------------------+                  |
|                                                                      |
|                  (slams onto black -> fades out)                     |
+----------------------------------------------------------------------+
```

- **Visuals:** Instant snap to pitch black. The final logo from the Title Design Doc slams dead-center onto the screen, holds briefly, then fades directly into the live panning 3D Main Menu (or straight into Sector 1 control on New Game).  
- **Audio:** A single massive metallic blast-door slam coinciding with the title appearing. Heavy reverb decay fading back into the quiet ambient hum.

## 4. Implementation Summary

- Total unique assets required beyond existing game content: one Core Relay terminal model/emissive set, one power-conduit emissive animation, and the title logo texture.  
- Everything else reuses the live player camera, HUD elements, weapon viewmodel, and Main Menu room node.  
- The Plating lock-in chime is intentionally shared with the in-game regeneration completion sound so the audio identity is consistent from the first second of the experience.

---

## As Built

What the current game does. The text above is the original intent.

An eight-scene film of 90 seconds, then a playable arrival. It plays on the first
run of a save and for a new war; hold the skip button for 0.6 s to leave. See
[intro](../../presentation/intro.md).
