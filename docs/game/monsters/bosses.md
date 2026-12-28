# Rulers

The bosses. A ruler is assembled from a body, four attacks, a trick, a ground and
a turn. The code is `crates/prodigon-sim/src/boss.rs`.

## Bodies

All are Anchors that never flinch, cannot be staggered or gibbed, engage at 60 m,
cool down for 1.2 s and heal 100 on death.

| Ruler | Health | Speed (m/s) | Radius × height (m) | Movement |
|---|---|---|---|---|
| Furnace Titan | 2400 | 2.6 | 1.4 × 3.8 | Walks |
| Drowned Engine | 2800 | 1.6 | 1.6 × 3.8 | Walks |
| Mother Stitch | 2600 | 2.0 | 1.4 × 3.8 | Walks |
| The Bellkeeper | 3000 | 2.6 | 1.4 × 4.2 | Walks |
| Stormkite | 2000 | 4.0 | 1.3 × 2.4 | Flies |
| The Hivemind | 2300 | 2.0 | 1.5 × 2.6 | Walks |
| Slag Serpent | 2600 | 4.2 | 1.6 × 1.8 | Walks |
| The Twins (two bodies) | 1400 each | 3.6 | 0.9 × 2.6 | Walk |

The cooldown drops to 70% below two thirds health and 40% below one third.

## Attacks

Four of the 20 [attacks](README.md#attacks) (all but Burst). The ruler takes them
in turn, skipping to the next that reaches you. A player who fought the last one
mostly from more than 11 m meets one with Charge, Leap or Hook. A flying ruler
comes down to charge.

## Tricks

| Trick | While it holds | How to beat it |
|---|---|---|
| Hearts | Takes 15% | Break three hearts (keystones) |
| Echo | Takes 30% | Bash its shots back within 4.5 m: 5 s open, loses 3% health |
| Roof | Takes 50% | Shoot down a hung stone: 6 s open, loses 7% health; three return every 12 s |
| Rear | Front hits (not blasts) do 40%; turns slowly | Get behind it |
| Fires | Takes 50%, regains 0.8% health a second | Smother three fires (keystones) |
| Keepers | Takes 15% | Kill its two Plated Wardens |
| Walls | Takes 25% | Make its charge hit a wall: 5 s open |
| Shield | Takes 20% for 8 s of every 14 s | Wait |

"Open" means full damage. An Echo ruler always has an attack that fires shots.

## Grounds

Acts every 5 seconds.

| Ground | Effect |
|---|---|
| Slag | Three slag patches around you |
| Rubble | Three falling patches |
| Presses | A line of five steam jets |
| Dark | Nothing hurts; it is dark |
| Gas | A wide gas patch on you |
| Frost | A shockwave ring from the side |
| Live | A ring from the ruler's post |
| Brood | Calls a Leechling while fewer than four live |

Patches arm after 0.9 s, last 3 s and do 14 damage a second. Rings do 14.

## Turns at half health

| Turn | Effect |
|---|---|
| Split | Calls two Swift Hulks |
| Flight | Takes to the air |
| Shed | 60% faster and takes 25% more |
| Wake | The ground acts twice as often |
| Call | Calls three Carvers |
| Mend | Regains 15% health |
| Frenzy | 25% faster, cooldown 40% |
| Quake | A 20 m ring, and new attacks; the one its trick needs stays |

## Choosing a ruler

- Walls needs Charge and a ruler that walks. Rear and Flight never go to the
  Stormkite; Split never goes to the Twins.
- The last four fights are remembered: a new ruler shares at most two of the five
  parts with each (attacks count as one, shared at three of four) and never the
  trick.
- The war table warns of its trick, ground and turn.
- The last fight of the story is a ruler fixed by the save.

## See also

[Monsters](README.md) · [Roster](roster.md) · [Combat](../combat.md) ·
[Missions](../missions.md) · [Campaign](../campaign.md) ·
[Base and story](../base-and-story.md)
