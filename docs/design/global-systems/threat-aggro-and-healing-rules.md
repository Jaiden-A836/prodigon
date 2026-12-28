# Global Threat, Aggro & Healing Rules

## Overview

These rules sit above the individual entity state machines and apply uniformly across every sector and encounter permutation. They are the primary systems that reward aggression and guarantee predictability.

## 1. Healing on Kill

### Chip Heals (Fodder)
- Every Fodder death triggers a minor instant health recovery.  
- Magnitude is small enough that it does not trivialize damage, but large enough that clearing a pack feels immediately rewarding.  
- Purpose: reinforce the fantasy that aggressive movement and constant clearing is the correct playstyle.

### Burst Heals (Duelist & Anchor)
- Execution of a Duelist or Anchor triggers a major burst health restoration.  
- Magnitude is significant and is intended to be a noticeable power spike.  
- Purpose: make the high-value targets feel worth the focused attention and risk required to remove them.

### Design Notes
- Heals are instant and non-over-time so that the feedback loop is tight.  
- Heal values should be tuned against the average damage the corresponding role can deal in the time it takes to kill it.  
- Visual and audio feedback must be clear and satisfying; the player should never be unsure whether a heal occurred.  
- **Critical distinction:** These heals restore **base Health only**. They never refill the Plating buffer.

## 2. Aggro & Targeting Rules

### No Dynamic Aggro Tables
Enemies **do not** maintain or recalculate pathfinding or targeting priority based on:
- Damage dealt by the player  
- Healing performed  
- Time spent in combat  
- Any other player action metric

### Targeting Resolution
All targeting is resolved by two factors only:

1. **Proximity** – distance (and line-of-sight where required by the role)  
2. **Phase gates** – global director signals that open or close engagement permissions

This rule is absolute. It guarantees that AI behavior remains predictable across every sector permutation and that “aggro management” never becomes a hidden mechanical skill.

### Consequences for Design
- Players cannot “pull” enemies by shooting them from far away if the phase gate is closed.  
- Players cannot “drop aggro” by simply stopping damage.  
- The only ways to change which enemies are currently engaged are spatial (move out of proximity) or director-driven (phase change).

## 3. Interaction with the Three-Phase Cycle

Because targeting never changes mid-attack, once an entity has committed to EXECUTION against a player, that commitment is honored for the full duration of Execution + Recovery. This further reinforces the readability and exploitability of the telegraph system.

## 4. Global Director Authority

The director may at any time:
- Force groups of entities into or out of engagement  
- Open or close phase gates  
- Trigger scripted recoveries or coordinated attacks  

Individual entities never override or negotiate these signals. The deterministic FSM always yields to the director.

## 5. Interaction with Plating Buffer

- Incoming damage always hits Plating first.  
- Overflow bleeds into base Health.  
- Kill heals (chip or burst) restore base Health only.  
- Plating regenerates solely from a damage-free timer (see regenerating-plating-buffer.md).  
This separation keeps the aggression reward loop clean and prevents Plating from becoming a second health pool that players try to “play around.”

---

## As Built

What the current game does. The text above is the original intent.

- Kills heal by monster: 5 for fodder, 30 for a Duelist, 40 for an Anchor, 100
  for a boss. Elites give double, and gear or curses can change the amount.
  Kills never refill plating.
- No aggro table. Monsters hurt by other monsters turn on them for a while.
- Later Pit sectors multiply damage taken by a threat factor; see
  [difficulty scaling](../../game/sectors.md#difficulty).
- Added on top: a kill briefly speeds the player up. There are no kill chains or
  overdrive.
