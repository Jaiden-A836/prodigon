# Entity AI – Shared State Machine Specification

## Overview

Every combat entity in Prodigon runs the same underlying deterministic finite state machine. Role-specific parameters (speeds, distances, animation lengths, attack types) are injected as data; the state graph itself never changes.

This guarantees that a player who has learned the three-phase rhythm of one enemy immediately understands the rhythm of every other enemy.

## Core State Graph

```
[IDLE / HOLD / STRAFE]
        │
        ▼ (distance threshold or director signal)
[APPROACH / WIND-UP]
        │
        ▼ (wind-up timer or distance reached)
[EXECUTION]
        │
        ▼ (execution animation complete)
[RECOVERY]
        │
        ▼ (recovery timer complete)
[COOLDOWN]
        │
        └──► back to IDLE / HOLD / STRAFE
```

### State Definitions

| State               | Purpose                                      | Interruptibility             | Player Expectation                          |
|---------------------|----------------------------------------------|------------------------------|---------------------------------------------|
| IDLE / HOLD / STRAFE| Default non-combat or repositioning behavior | High                         | Safe to engage or ignore                    |
| APPROACH / WIND-UP  | Close distance or begin heavy telegraph      | Medium (can still be staggered) | Intent is visible; prepare to dodge      |
| EXECUTION           | Committed attack trajectory                  | Low / None                   | Vulnerability window – punish if possible   |
| RECOVERY            | Locked post-attack animation                 | None                         | Free damage or repositioning window         |
| COOLDOWN            | Short internal timer before re-entry         | High                         | Temporary reduction in pressure             |

## Distance Polling Rules

- Polling occurs at a fixed rate (recommended 10–15 Hz) rather than every frame to keep determinism cheap and reproducible.  
- Thresholds are role-specific and stored as constants.  
- Once an entity enters APPROACH, it does not re-evaluate the target until it returns to IDLE/COOLDOWN. This prevents mid-attack target switching and keeps the three-phase cycle honest.

## Global Director Signals

The director may force any entity (or group of entities) into a specific state or force a phase transition. Typical uses:

- Wave start / wave end  
- Sector ownership change  
- Scripted “all enemies recover now” for cinematic or tutorial beats  

Entities never refuse a director signal. The FSM always yields.

## Animation Commit Points

At the moment an entity transitions into EXECUTION, the following become immutable for the duration of that state:

- Target position / direction at the instant of commit  
- Attack trajectory (melee arc, projectile spawn point & velocity, AOE shape)  
- Animation length  

This is the mechanical foundation of the “telegraph → punish” gameplay loop. The player can always trust that once the commit happens, the attack will play out exactly as telegraphed.

## Interaction with Plating & Healing

- Damage dealt during EXECUTION hits the player’s Plating buffer first (see regenerating-plating-buffer.md).  
- Kill credit for chip/burst heals is awarded only on confirmed death, never during the Recovery or Cooldown states of the dying entity.

---

## As Built

What the current game does. The text above is the original intent.

States are Idle, Approach, Execution, Recovery and Cooldown, as drawn in
[monsters](../../game/monsters.md#state-machine).

- Added: hit reactions (flinch), stagger from bash, shove and slide, and gibbing.
- The attack is chosen when the enemy engages and is not re-picked.
- The wind-up event is sent when the approach begins, so its cue can lead the
  attack by some distance. See [open items](../roadmap.md#known-gaps).
