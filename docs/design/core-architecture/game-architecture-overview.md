# Prodigon – Core Architecture Overview

## Purpose

This document establishes the high-level architectural invariants that every other system in Prodigon must respect. It is deliberately concise and non-negotiable. All later documents (AI roles, rendering, UI, game states) are downstream of these rules.

## 1. Deterministic Finite State Machine (FSM) Only

All entity behavior is expressed as discrete, mutually exclusive states.  
There are **no** behavior trees, utility AI, GOAP planners, or continuous decision graphs.

**Rationale**  
- Guarantees frame-to-frame reproducibility for debugging, replay, and eventual netcode.  
- Makes enemy intent readable to the player after a short learning period.  
- Forces designers to solve problems through clear telegraphs and recovery windows rather than opaque scoring systems.

**Implementation Notes**  
- State transitions are driven by distance polling (sphere or capsule checks) and global director signals (phase gates, wave timers, sector ownership).  
- Distance thresholds are fixed per role and never modified at runtime by player DPS, threat values, or any other dynamic metric.  
- A single “global director” component may broadcast phase changes; individual entities never negotiate among themselves or share threat lists.

## 2. The Three-Phase Attack Cycle (Sacred)

Every offensive action performed by any entity must pass through exactly these three phases in order:

1. **Approach / Wind-up**  
   Spatial positioning + telegraphed intent. Animation and movement remain interruptible or dodgeable in most cases.

2. **Execution / Telegraph Commit**  
   The strike trajectory is locked. Animation is committed. This is the primary vulnerability window for the player.

3. **Recovery / Punish**  
   Locked animation state. Player is expected to exploit spacing, gun-bash, or reposition for a free counter.

No attack may skip a phase or blend them into a continuous “combo string” that hides recovery. This rule is absolute across Fodder, Duelist, and Anchor.

## 3. Decoupled Entity-Component-System Topology

- Game state, enemy logic, arena modules, and director signals live as pure data.  
- Rendering pipeline is completely isolated and can be swapped or disabled without affecting simulation.  
- This separation is mandatory for the retro-rendering approach (nearest-neighbor, affine mapping, vertex jitter) described in the visual specs.

## 4. No Dynamic Aggro Tables

Enemies do not maintain a threat list ordered by damage dealt, healing performed, or any other player action.  
Targeting is resolved solely by:

- Current proximity (distance + line-of-sight where required by the role)  
- Active phase gate (global director signal)

This rule is absolute. It ensures that every sector permutation feels consistent and that “aggro management” never becomes a hidden skill check.

## 5. Perspective & Presence

Prodigon is a true 3D first-person game.  
2D, top-down, or orthographic views are rejected because they destroy the physical relationship between player hitbox, gun-bash range, sightlines, and enemy recovery windows.

## 6. Survivability Philosophy (New Integration)

Base health is restored exclusively through aggressive combat (chip heals on Fodder, burst heals on Duelist/Anchor).  
A passive regenerating Plating buffer exists only as a thin safety net against stray chip damage. It never replaces the need to kill enemies for health. Full details live in `global-systems/regenerating-plating-buffer.md`.

## 7. Flow & Friction Philosophy (New Integration)

State transitions (Main Menu → In-Game → Paused → Settings → Game Over) must be immediate. No heavy loading screens, lengthy animations, or duplicated option screens. Full state machine and transition rules live in `game-flow/game-states-and-flow.md`.

---

## As Built

What the current game does. The text above is the original intent.

- Simulation and presentation are separate crates; see [architecture](../../engineering/architecture.md).
- Monsters share one state machine. Bosses add their own rules on top.
- Targeting uses no aggro table. Added since: monsters that sleep or patrol until
  alerted, and monsters that turn on each other.
- Attacks keep their wind-up, execution and recovery.
- Survivability is as described: heal by killing, thin self-refilling plating.
