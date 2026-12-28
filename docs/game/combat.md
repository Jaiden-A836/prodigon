# Combat

How damage, healing and killing work. Numbers are collected in
[tuning](tuning.md).

## Health and plating

| Pool | Size | Refills by |
|---|---|---|
| Health | 100 | Killing |
| Plating | 25 (35 with Thicker Plate) | Waiting |

- Plating takes damage first; the overflow reaches health.
- Plating starts refilling after 3.5 s without damage and fills in 0.8 s.
- Incoming damage is multiplied by the mission's harm rules, by 1.35 for a
  Brittle [curse](gear.md#curses), and by the
  [threat](sectors.md#difficulty) of a terminal sector or the Brittle
  mutator. This includes slag and your own blasts.
- In a mission, the suit returns you once to the start at full health instead of
  dying, unless the war's rules forbid it.

## Healing

A kill heals at once, never above 100 and never plating.

| Killed | Health |
|---|---|
| Fodder | 5 (Skitters and parasites 2) |
| Duelist, Support, Nest | 30 |
| Anchor | 40 |
| Ruler | 100 |

Elites heal double. Mission rules change the amount; a Gluttonous gun stops it.
Every kill also makes you 15% faster for 1.5 s.

## How a hit is worked out

For a direct weapon hit, in order: the twist, head and sight bonuses, mission
damage rules, powers, curse, Wrath, and a [shatter](monsters/README.md#status-effects).
Then the target's protection: ward, ruler guard, shields, weakness, the
Bulwark's front, plate and any strain shell.

Head hits count double for the precision types (see [weapons](weapons.md)). All
pellets of one shot land as a single blow.

## Stagger and stun

A **stagger** cancels the attack and sends the enemy into recovery. It also
breaks a ward.

| Source | Fodder | Duelist, Support | Anchor |
|---|---|---|---|
| Melee, Toll's Peal, Bell grenade | Any time except recovery | While approaching or winding up | Never |
| Sliding into it | While approaching or attacking | No effect | No effect |

A **stun** (Boiler shove, Toll, Ram, pinned by a spike, Shock and others) is a
long flinch: it stalls an idle or approaching enemy of any role except rulers.

Pausing freezes the whole fight.

## Melee

| Property | Value |
|---|---|
| Damage | By [weapon](gear.md#melee-weapons); doubled against a target in recovery |
| Reach | By weapon, past the target's body, in a forward cone |
| Cooldown | By weapon |

It hits everything in the cone that is in sight. Firing is blocked for the first
60% of the cooldown. The same press shoves a [barrel](sectors.md#barrels).

## Grenade

| Property | Value |
|---|---|
| Cooldown | By [kind](gear.md#grenades): 6 to 20 s |
| Fuse | 1.4 s, or on touching an enemy |

Grenades fall and bounce, losing speed. The values below are the Frag's.

## Explosions

| | Grenades and barrels | Weapon explosions |
|---|---|---|
| Damage at the edge | 40% | 50% |
| Damage to you at the centre | 20% | 10% |

- Walls block them. They set off barrels, so blasts chain.
- They throw whoever is caught, including you, which can be used to gain height.
- A monster's own blast (Bloater, Gasbag, Volatile) does half its damage to you.

## Gibs

A body comes apart when the final blow exceeds its remaining health by the limit.
Blasts need a quarter of it.

| Species | Overkill to gib |
|---|---|
| Most Fodder | 14 |
| Skitter, Cinderwasp, parasites | 6 |
| Leechling | 8 |
| Duelist, Support | 45 |
| Anchor | 80 |
| Bloater, Gasbag, Nest, Keystone | 1 |
| Ruler | Never |

A body left lying can be burst by a shot, a blast or melee, and then cannot be
raised. It is safe for the first 0.4 s.

## See also

[Weapons](weapons.md) · [Gear](gear.md) · [Monsters](monsters/README.md) ·
[Levels](levels.md) · [Effects](../presentation/effects.md) ·
[Sound effects](../presentation/sound-effects.md) ·
[Simulation events](../engineering/simulation-events.md)
