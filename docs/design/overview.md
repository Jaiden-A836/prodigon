# PRODIGON

> Superseded in part: the built game is described in [missions](../game/missions.md).
### Design Overview

**Prodigon** is a true 3D first-person combat game built around readable telegraphs, continuous movement, and aggressive spatial play. It rejects modern complexity in favor of deterministic systems, industrial minimalism, and a deliberate retro aesthetic that echoes early software-rendered shooters while remaining fully contemporary in structure.

The core fantasy is simple and forceful: you are a Vanguard reactivated inside a dead megastructure. Your only reliable path to survival is forward momentum—clearing pressure, punishing recovery windows, and converting kills into health. There is no scavenging loop, no ammo management, and no dynamic aggro table to manage. Everything is designed so that skill expression lives in positioning, timing, and rhythm.

---

## Core Pillars

1. **Deterministic Finite State Machines**  
   Every enemy runs the same underlying state graph. There are no behavior trees, utility AI, or threat lists. Behavior is driven by distance polling and global director signals. Once a player learns the rhythm of one enemy, they understand every enemy.

2. **The Three-Phase Attack Cycle**  
   All attacks follow a strict, non-negotiable sequence:  
   - **Approach / Wind-up** — spatial positioning and telegraphed intent  
   - **Execution** — trajectory is locked; vulnerability window opens  
   - **Recovery** — locked animation; the player’s primary punish opportunity  

   This cycle is sacred. No attack may hide its recovery or blend phases into an opaque string.

3. **Spatial Literacy Over Resource Management**  
   Strafing while firing is the primary defense. Melee (gun-bash) is a deliberate, high-commitment action that requires closing the gap. Weapons are static tools with no reload. Cooldowns are managed through positioning and weapon cycling, not resource bars.

4. **Aggression Is the Only Reliable Heal**  
   Base health is restored exclusively through combat:  
   - Fodder deaths → minor chip heals  
   - Duelist or Anchor executions → major burst heals  

   A thin regenerating Plating buffer exists only as a passive safety net against stray chip damage. It never replaces the need to kill.

5. **Predictability as a Feature**  
   Enemies do not recalculate targeting based on player DPS or any other action metric. Targeting is proximity + phase-gate only. The result is consistent, learnable behavior across every sector permutation.

6. **Industrial Minimalism**  
   The visual and UI language is heavy, bolted, high-contrast, and deliberately sparse. Center screen stays open for combat. Every on-screen element serves an immediate mechanical purpose.

---

## Combat Roles

Three distinct enemy roles create layered pressure without requiring complex AI:

**Fodder / Pressure**  
Overwhelm through density and speed. Predatory pursuit, short lunges, high spawn count. Their job is to force continuous movement and deny heavy cover. Deaths feed the chip-heal economy. Fragile and highly punishable.

**Duelist / Precision**  
Direct counter to static play. Lateral strafing, narrow optimal range, heavy telegraphs, extended recovery. Standing still is punished; correctly reading the wind-up yields a large punish window and a burst heal. The skill-check unit of an encounter.

**Anchor / Area-Denial**  
Spatial control and lane locking. Slow, ponderous, sector-anchored. Large AOE or hazard attacks with long wind-ups and very long recovery. Their presence changes the geometry of the fight. Removing one is a high-value objective that opens space and grants a burst heal.

All three roles share the identical three-phase state machine. Only data (speeds, distances, animation lengths, attack shapes) differs.

---

## Player Survivability

**Base Health** is restored only by killing. Chip heals from Fodder keep the player topped up during aggressive clears; burst heals from Duelists and Anchors provide significant recovery spikes for focused play.

**Regenerating Plating Buffer** is a thin (20–25% of max health), completely passive safety net.  
- All incoming damage hits Plating first; overflow bleeds into base Health.  
- After 3–4 seconds of taking no damage, Plating rapidly refills.  
- Any hit resets the timer.  
- Kill heals never refill Plating.  

The buffer exists to absorb stray Fodder bites and residual hazards without becoming a second health pool the player can play around. Continuous pressure keeps it suppressed, reinforcing the value of clearing packs.

---

## Visual & Rendering Identity

Prodigon rejects PBR in favor of a deliberate Quake-1 software-renderer aesthetic achieved through modern techniques:

- Nearest-neighbor filtering (crisp, pixelated textures)  
- Affine texture mapping (intentional warp and shimmer)  
- Vertex jitter (geometric instability per frame)  
- Fully baked vertex lighting (zero dynamic lights)  
- Desaturated industrial palette: slate grays, rusted browns, dark ochres  
- Strict limitation to one or two desaturated accent hues (sulfur yellow for objectives, oxidized copper for hazards and Plating feedback)

Perspective is true 3D first-person only. The entire rendering pipeline is decoupled from simulation so the retro look never pollutes game logic.

---

## Controls & Input Philosophy

Movement and combat are built around continuous mobility:

- WASD + Sprint (Shift) + Jump (Space) + Slide/Crouch (Ctrl)  
- Primary / Secondary fire on mouse buttons  
- Dedicated gun-bash (F)  
- Grenade (Q) with timed cooldown  
- Weapon select 1/2/3  
- Interact (E), Pause (Esc)

Strafing while firing is the expected baseline. Melee requires intentional positioning. There is no reload. Equipment cooldowns are immutable ticks—strategy lives in space and timing, not resource waiting.

---

## Game Flow & States

Five primary states with immediate, low-friction transitions:

- **Main Menu** — live 3D camera pan through an idle industrial room; mouse-driven buttons (Play / Settings / Quit)  
- **In-Game** — full simulation, locked cursor, minimal HUD  
- **Paused** — frozen frame + desaturated overlay; Resume / Restart / Settings / Main Menu  
- **Settings** — single shared panel (Audio / Quality / Controls) that remembers its origin and returns cleanly  
- **Game Over** — brief desaturated freeze + impact sound; ultra-fast Retry or return to Main Menu

No heavy loading screens, no duplicated option menus, no background combat simulation while menus are open. Restart and Retry paths skip the intro and drop the player straight back into a fresh run with full health and plating.

---

## UI & HUD

Industrial minimalism carried into every screen. The in-game HUD splits the classic bottom bar into compact corner blocks so the center and lower sightlines stay clear:

- Top-left: sector indicator  
- Top-right: active mutator tag (if any)  
- Center: minimal reticle (subtle expand when gun-bash range is available)  
- Bottom-left: stacked Plating buffer + Health bar  
- Bottom-right: three weapon slots + grenade status  

Menus are mouse-first with clear hover states and optional keyboard accelerators. All panels share the same bolted-iron visual language.

---

## Title, Branding & Intro

The official name is **PRODIGON**. Logo treatments deliberately evoke heavy 1990s Quake-era bitmap marks—riveted iron, weathered slate, hard bevels, low pixel density. Multiple variants exist (monolithic block, kinetic slant, corroded dither, framed plaque, deep drop-shadow) so the final lockup can be chosen for maximum weight and readability against the live Main Menu camera.

A short (~20 second) intro sequence plays only on true New Game starts. It establishes the dead megastructure, the Core Relay, and the Vanguard’s reactivation purely through environment, emissive lighting, and sound—no voiceover or text dumps. It reuses existing camera, HUD, and room assets for solo-friendly production scope and is hold-to-skip at any time.

---

## What Prodigon Is (and Is Not)

**Prodigon is:**  
A kinetic, readable, aggression-rewarding first-person combat game where every system—AI, healing, movement, UI, and rendering—exists to keep the player focused on space, timing, and forward pressure inside a decaying industrial megastructure.

**Prodigon is not:**  
A looter, a cover shooter, a resource-management game, or a complex AI sandbox. It does not hide information behind dynamic threat tables or lengthy recovery strings. It does not ask the player to scavenge, reload, or manage secondary inventories.

The entire design is built so that a player who is moving, reading telegraphs, and killing things is always doing the correct thing. Everything else is stripped away or made deliberately passive so that the core loop remains pure.

---

*This overview synthesizes the full design documentation. For implementation detail, refer to the individual specification files inside the design docs package.*
