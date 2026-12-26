# Weapons

Three weapons, always carried, no ammunition and no pickups. Defined in
`crates/prodigon-sim/src/weapons.rs`. All are instant-hit.

| | Riveter | Boiler | Lance |
| --- | --- | --- | --- |
| Slot | 1 | 2 | 3 |
| Role | Mid range, fast | Close range spread | Long range, piercing |
| Damage | 14 | 11 × 10 | 120 |
| Cooldown | 0.11 s | 0.75 s | 1.2 s |
| Spread (half angle) | 0.014 rad | 0.1 rad | none |
| Range | 45 m | 20 m | 80 m |
| Pierces enemies | No | No | Yes |
| Knockback per hit | 3 | 1.7 per pellet | 12 |
| Nominal damage per second | 127 | 147 | 100 per target |

Cooldowns are counted in 1/60 s steps, so real rates can be slightly below the
nominal figure.

## Secondary actions

| Weapon | Effect | Cooldown |
| --- | --- | --- |
| Riveter | Three rivets at once (up to 42), then a 0.22 s pause | 0.8 s |
| Boiler | Shove: everything within 5 m ahead takes 4 damage, is thrown and staggered | 2.0 s |
| Lance | Zoomed sight while held; slows mouse look to 0.4× | none |

## Shared rules

- Each weapon keeps its own cooldown, so switching away does not reset it.
- Shots stop at walls and hit barrels as well as enemies. The Lance passes
  through every barrel and enemy on its line until it meets the level.
- Firing the Boiler in mid-air pushes you backwards along your aim.
- [Overdrive](combat.md#chain-and-overdrive) shortens cooldowns to 0.7×.
- A [bash](combat.md#bash) briefly blocks firing.

## Hits to kill

Every hit landing, sector 1, no bash bonus.

| Target (health) | Riveter rivets | Boiler blasts | Lance shots | Grenades at centre |
| --- | --- | --- | --- | --- |
| Fodder (30) | 3 | 1 | 1 | 1 |
| Duelist (140) | 10 | 2 | 2 | 1 |
| Anchor (360) | 26 | 4 | 3 | 3 |

## Choosing

- **Riveter:** the default. Keeps pressure on Fodder and finishes wounded
  Duelists.
- **Boiler:** packs and anything that has closed in. The shove buys space when
  surrounded.
- **Lance:** line up Fodder, or hit a Duelist from across the hall. One Lance shot
  plus one bash kills a Duelist.

## See also

[Combat](combat.md) · [Monsters](monsters.md) ·
[Models and animation](../presentation/models-and-animation.md) ·
[Sound effects](../presentation/sound-effects.md) ·
[Adding content](../engineering/adding-content.md)
