# Combat

How damage, healing and killing work. Numbers are collected in
[tuning](tuning.md).

## Health and plating

| Pool | Size | Refills by |
| --- | --- | --- |
| Health | 100 | Killing enemies |
| Plating | 25 | Waiting |

- Plating takes damage first; the overflow reaches health.
- Plating starts refilling after 3.5 s without damage of any size, and fills from
  empty in 0.8 s.
- Every incoming hit is multiplied by the sector's
  [threat](sectors.md#difficulty-scaling) before it is applied. That includes
  slag, vents and your own blasts.

## Healing

A kill restores health at once. It never restores plating and never goes above
100.

| Killed | Health restored |
| --- | --- |
| Fodder | 5 |
| Duelist | 30 |
| Anchor | 40 |

## Hit reactions

Every hit pushes the target along the shot and counts toward a flinch.

| Role | Knockback divisor | Damage to flinch | Flinch |
| --- | --- | --- | --- |
| Fodder | 1 | 8 | 0.18 s |
| Duelist | 2 | 45 | 0.28 s |
| Anchor | 7 | 140 | 0.30 s |

A flinch freezes movement and wind-up only while the enemy is idle or
approaching. A committed attack and its recovery play out regardless. All pellets
of one Boiler blast land as a single blow.

## Stagger

A stagger cancels the current phase and sends the enemy into recovery.

| Source | Fodder | Duelist | Anchor |
| --- | --- | --- | --- |
| Bash | Any time except recovery | While approaching or winding up | Never |
| Boiler shove | Same | Same | Never |
| Sliding into it | While approaching or attacking | No effect | No effect |

Pausing or losing the run freezes monsters, gore and effects in place.

## Bash

| Property | Value |
| --- | --- |
| Damage | 45, doubled (90) against a target in recovery |
| Reach | 2.4 m beyond the target's body, within a forward cone |
| Cooldown | 0.6 s |

The bash hits every enemy in the cone that is in sight. Firing is blocked for the
first 0.36 s of its cooldown. The same key press shoves a
[barrel](sectors.md#barrels) in front of you.

## Grenade

| Property | Value |
| --- | --- |
| Cooldown | 5 s |
| Fuse | 1.4 s, or on touching an enemy |
| Radius | 6.5 m |
| Damage | 150 at the centre |

Grenades fall, bounce off level geometry and lose speed on each bounce.

## Explosions

Grenades and barrels share one rule:

- Damage and push fall from 100% at the centre to 40% at the edge of the radius.
- Walls block them.
- They damage other barrels, so blasts chain.
- A player caught in one takes 20% of the damage and is thrown, which can be used
  to gain height.

## Gibs

An enemy comes apart when the killing blow exceeds its remaining health by the
limit below. Explosions need only a quarter of it.

| Role | Overkill to gib | From a blast |
| --- | --- | --- |
| Fodder | 14 | 3.5 |
| Duelist | 45 | 11.25 |
| Anchor | 80 | 20 |

A body left lying can also be burst by a shot, a blast or a bash. It can then no
longer be raised. A body is safe for the first 0.4 s, so the killing volley does
not burst it.

## Chain and overdrive

```mermaid
stateDiagram-v2
    [*] --> Idle
    Idle --> Chaining: kill
    Chaining --> Chaining: kill within 4 s
    Chaining --> Overdrive: 5th kill
    Overdrive --> Overdrive: kill within 4 s
    Chaining --> Idle: 4 s without a kill
    Overdrive --> Idle: 4 s without a kill
```

During overdrive weapon and secondary cooldowns are multiplied by 0.7.

## Score

| Role | Base value |
| --- | --- |
| Fodder | 10 |
| Duelist | 50 |
| Anchor | 100 |

A kill scores its base value times the current chain length, capped at 10. The
run also records total kills and the best chain.

## See also

[Weapons](weapons.md) · [Monsters](monsters.md) ·
[Effects](../presentation/effects.md) ·
[Sound effects](../presentation/sound-effects.md) ·
[Simulation events](../engineering/simulation-events.md)
