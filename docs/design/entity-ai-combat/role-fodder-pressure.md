# Role 1 – Fodder / Pressure

## Role Philosophy

Fodder exists to overwhelm through density and speed. Their job is not to deal large amounts of damage in isolation; their job is to force the player into continuous movement, deny heavy cover, and create windows where the player must choose between clearing trash or engaging a higher-priority threat.

They are the “pressure valve” of every encounter. Their deaths are the primary source of chip heals that keep the player’s base health topped up during aggressive play.

## Design Goals

- High spawn density is viable because individual units are fragile and predictable.  
- Swarming behavior should feel predatory rather than random.  
- Deaths must feel rewarding (chip heal) so that aggressive clearing is always tempting.  
- They must never feel “smart.” Their intelligence is purely spatial and rhythmic.

## AI Parameters

### Movement
- Predatory pursuit: always path toward the player’s current position (no predictive interception at this role).  
- Preferred movement speed is high; sprint is the default locomotion once APPROACH begins.  
- Pathing is directed to swarm—multiple fodder will deliberately converge on the same sector rather than spread evenly.

### Ranged (when applicable)
- Low accuracy.  
- High fire rate / short cycle time.  
- Purpose is suppression and forcing the player to keep moving, not precision damage. Stray hits are exactly what the Plating buffer is designed to absorb.

### Melee
- Primary tool: short-range lunge or rapid bite.  
- Extremely short wind-up, brief recovery.  
- Designed to be interruptible by a well-timed gun-bash or slide.

## State Loop (Detailed)

```
[IDLE]
  └─► distance < detection radius or director “engage” signal
[APPROACH]
  - Sprint toward player
  - Continuous distance check against melee threshold
  - Animation: aggressive run / scuttle
[EXECUTION]
  - Melee lunge or rapid bite
  - Trajectory locked at commit
  - Very short duration
[RECOVERY]
  - Brief deceleration / stumble animation
  - Player can freely gun-bash or reposition
[COOLDOWN]
  - Short internal timer (role-specific)
  - Returns to IDLE and immediately re-evaluates
```

## Tuning Levers

| Parameter           | Effect on Feel                       | Recommended Range |
|---------------------|--------------------------------------|-------------------|
| Detection radius    | How early they start the chase       | Medium-large      |
| Melee threshold     | When they commit to the lunge        | Close             |
| Wind-up duration    | How readable the attack is           | Very short        |
| Recovery duration   | How punishable they are              | Short             |
| Cooldown            | How quickly pressure reappears       | Short             |
| Health              | How many hits they survive           | Very low          |

## Implementation Notes

- Fodder should never enter a long HOLD state; they either idle briefly or immediately re-engage.  
- When multiple fodder are in APPROACH, slight randomization of sprint start times prevents perfect synchronization that looks robotic.  
- Death animation should be fast and clean so that chip heals feel responsive.  
- Because Plating regenerates only after a short damage-free window, dense Fodder packs that keep landing chip hits will keep the buffer suppressed—another reason aggressive clearing is rewarded.

---

## As Built

What the current game does. The text above is the original intent.

The first two monsters of this role are the **Gnasher** (bite) and the
**Retcher** (three slow bolts). More have joined them; see the
[roster](../../game/monsters/roster.md).
