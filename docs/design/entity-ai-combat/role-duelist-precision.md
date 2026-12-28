# Role 2 – Duelist / Precision

## Role Philosophy

The Duelist is the direct counter to the player’s spatial advantage. Where Fodder force continuous movement through numbers, the Duelist forces kinetic rhythm and spacing discipline. Standing still or camping a strong sightline is punished; constant lateral movement and timing the recovery windows is rewarded.

They are the “skill check” of an encounter. Successfully reading and punishing a Duelist yields a major burst heal, reinforcing that focused attention on high-value targets is worthwhile.

## Design Goals

- Attacks must be highly telegraphed and therefore highly readable.  
- Optimal engagement distance is narrow; the player must actively manage range.  
- Extended recovery is the primary reward for correctly reading the telegraph.  
- Death should feel significant (burst heal) because the unit demanded focused attention.

## AI Parameters

### Movement
- Lateral strafing is the default idle/hold behavior.  
- Constant distance checking against an optimal fire/strike range.  
- Will actively backpedal or circle-strafe to maintain that range.  
- Never charges blindly like Fodder; approach is deliberate and often paired with a heavy wind-up animation.

### Attacks
- Predictable, high-telegraph projectiles **or** gap-closing strikes.  
- High velocity once committed.  
- Clear audio + visual cue at the start of WIND-UP.

## State Loop (Detailed)

```
[IDLE / STRAFE]
  - Circles or holds preferred distance
  - Continuously evaluates line-of-sight and range
  └─► conditions met (range + LOS + cooldown ready)
[APPROACH / WIND-UP]
  - Heavy telegraph animation begins
  - May take one or two steps to perfect positioning
  - Player has clear time to react
[EXECUTION]
  - High-velocity shot or committed gap-closing strike
  - Trajectory fully locked
[RECOVERY]
  - Extended vulnerable pause
  - Animation is deliberately long and non-interruptible
  - This is the primary punish window
[COOLDOWN]
  - Returns to STRAFE behavior
```

## Key Design Constraints

- Wind-up must be long enough that a player who is paying attention can always react.  
- Recovery must be long enough that a successful dodge or block yields a meaningful counter-attack opportunity.  
- The unit should feel “honorable”—it telegraphs, commits, and then pays the price if the player answered correctly.

## Tuning Levers

| Parameter            | Effect on Feel                          | Recommended Range |
|----------------------|-----------------------------------------|-------------------|
| Preferred range band | How tightly the player must manage distance | Narrow         |
| Wind-up duration     | Readability of intent                   | Medium-long       |
| Recovery duration    | Size of the punish window               | Long              |
| Projectile speed     | How hard it is to dodge after commit    | High              |
| Strafe speed         | How hard it is to stay in optimal range | Medium            |

## Implementation Notes

- Strafing should use a simple left/right oscillation or orbit around the player rather than complex pathfinding.  
- If the player closes the gap aggressively, the Duelist may transition into a defensive gap-closer of its own, but still through the same three-phase cycle.  
- Audio design is critical: the wind-up sound should be distinct and priority-mixed so it cuts through dense Fodder noise.  
- A Duelist kill is one of the two sources of major burst healing; the other is Anchor execution.

---

## As Built

What the current game does. The text above is the original intent.

The first Duelist, the **Warden**, orbits and either fires one fast bolt or
lunges. Its recovery is the main punish window, and shooting off an arm takes
away the matching attack. More Duelists have joined it; see the
[roster](../../game/monsters/roster.md).
