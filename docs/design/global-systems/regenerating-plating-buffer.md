# Player Survivability – Regenerating Plating Buffer

## 1. Design Philosophy

- **No Scavenging Loop**  
  Eliminates traditional armor pickups, vests, and persistent secondary loot. Combat stays focused on forward momentum and the existing kill-heal economy.

- **Safety Net Only**  
  Absorbs stray chip damage (low-tier Fodder hits, mutator hazards such as Atmospheric Venting, residual AOE, etc.) without ever replacing the need for aggressive healing through kills.

- **Zero Input Overhead**  
  Completely passive. Requires no extra buttons, consumables, or resource management. The player never has to think about “using” Plating.

## 2. Core Mechanics

### Capacity
Fixed at **20–25% of total max Health**.  
Exact percentage is a tuning lever; the important invariant is that it is a thin buffer, never a second full health bar.

### Damage Priority
All incoming damage hits the Plating buffer first.  
Any overflow after Plating is depleted bleeds directly into base Health.

### Regeneration Trigger
Automatically begins recharging after the player has avoided **all** incoming damage for a set delay (recommended 3–4 seconds).  
The delay is intentionally long enough that continuous Fodder pressure keeps the buffer suppressed, reinforcing the value of clearing packs.

### Recharge Behavior
Rapid linear refill back to cap once the delay has elapsed.  
Taking **any** hit (even 1 point of damage) immediately resets the regeneration delay timer to full. There is no partial progress; the timer is binary.

## 3. Health Economy Interaction

| Resource          | Restored By                          | Never Restored By                  |
|-------------------|--------------------------------------|------------------------------------|
| Base Health       | Fodder chip heals, Duelist/Anchor burst heals | Plating regeneration timer        |
| Plating Buffer    | Out-of-damage timer only             | Kill heals of any kind             |

This strict separation is intentional:
- Aggression (killing) is the only way to restore the “real” health pool.  
- Plating is pure defensive cushion against imperfect play or unavoidable chip.

## 4. UI & Feedback

### Readability
Single thin segmented bar layered immediately above (or tightly alongside) the primary Health bar.  
See the In-Game HUD wireframe in `ui-hud/ui-and-hud-layout.md` for exact placement.

### Audio / Visual Cues
- **Metallic / spark hit feedback** when damage is absorbed by Plating (distinct from the heavier impact sound used when base Health is hit).  
- **Distinct low-volume hum or crisp lock-in chime** when regeneration begins and when it completes.  
  The completion chime is the same cue used in the intro sequence when the Vanguard’s Plating indicator first comes online, creating a consistent audio identity.

## 5. Design Constraints & Edge Cases

- Plating never overheals or carries over between runs.  
- Plating is fully restored at the start of every fresh run (Main Menu → Play, Restart, Retry).  
- Mutators that deal continuous environmental damage will keep the regeneration timer suppressed for as long as the player remains in the hazard. This is intended.  
- The buffer is never visible as a numeric “armor” value that players can theory-craft around; it is a pure visual safety margin.

## 6. Rationale Summary

The Plating buffer exists so that a single stray Fodder bite or a late dodge on a Duelist projectile does not immediately punish the player with permanent health loss. At the same time, it is deliberately too thin and too easily suppressed to become a crutch. The only reliable way to stay alive remains the same as the original design: keep moving, keep killing, and collect the chip and burst heals that the combat system already provides.

---

## As Built

What the current game does. The text above is the original intent.

Plating is 25 against 100 health, refills after 3.5 s without damage and fills in
0.8 s. All damage, including your own blasts and floor hazards, passes through
it. Kills do not refill it; a trader found in a level can, for a price. See
[combat](../../game/combat.md).
