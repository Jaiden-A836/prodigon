# Monsters

Three roles run one shared state machine and differ only in data. The source is
`crates/prodigon-sim/src/enemy.rs`. Their looks and poses are covered in
[models and animation](../presentation/models-and-animation.md).

| Role | Model | Attacks | Job |
| --- | --- | --- | --- |
| Fodder (biter) | Gnasher | Bite | Constant pressure |
| Fodder (ranged) | Retcher | Spit | Pressure from a distance |
| Duelist | Warden | Bolt, Lunge | Demands precision and timing |
| Anchor | Hulk | Shockwave, Barrage | Denies ground |

## Body and movement

| | Fodder | Duelist | Anchor |
| --- | --- | --- | --- |
| Health | 30 | 140 | 360 |
| Speed (m/s) | 7.2 | 5.0 | 1.7 |
| Radius × height (m) | 0.4 × 1.1 | 0.45 × 2.1 | 1.0 × 2.6 |
| Engage range (m) | 50 | 38 | 20 |
| Cooldown after recovery | 0.5 s | 1.2 s | 1.4 s |
| Health given on kill | 5 | 30 | 40 |

## State machine

```mermaid
stateDiagram-v2
    [*] --> Idle
    Idle --> Approach: player in range
    Approach --> Execution: wind-up complete
    Execution --> Recovery
    Recovery --> Cooldown
    Cooldown --> Idle
    Approach --> Recovery: staggered
    Execution --> Recovery: staggered (biters)
```

| State | Behaviour | Your opening |
| --- | --- | --- |
| Idle | Holds, strafes or walks to its post | Free shots |
| Approach | Closes to commit range, then winds up | Interrupt it |
| Execution | Attacks along an aim locked when the wind-up ended | Sidestep |
| Recovery | Stands still | Bash does double damage |
| Cooldown | Faces you, does nothing | Free shots |

- An enemy engages only if its wave's gate is open. Duelists and spitters also
  need line of sight.
- The attack follows the distance while approaching and locks when the wind-up
  starts, which is also when its sound plays.
- Wind-up only starts inside commit range, and continues once started.
- Without line of sight, an approaching enemy follows the navigation field.

## Attacks

| Attack | Commit range | Wind-up | Active | Recovery | Damage |
| --- | --- | --- | --- | --- | --- |
| Bite | 4.2 m | 0.24 s | 0.34 s | 0.45 s | 8 |
| Spit | 13 m | 0.30 s | 0.36 s | 0.50 s | 4 × 3 |
| Bolt | 18 m | 0.90 s | 0.15 s | 1.50 s | 24 |
| Lunge | 5.5 m | 0.70 s | 0.30 s | 1.40 s | 20 |
| Shockwave | 10 m | 1.70 s | 0.70 s | 2.40 s | 30 |
| Barrage | 17 m | 1.50 s | 0.50 s | 2.20 s | 14 per second |

Damage is before the sector's [threat](sectors.md#difficulty-scaling).

## Gnasher (biter)

Runs straight at you and pounces at 11 m/s. Does not need to see you to engage.

**Fight it:** shoot it while it runs; back away from the pounce; bash, shove or
slide into it to break the attack. One Boiler blast clears a pack.

## Retcher (spitter)

A Fodder body that fires three loose, slow bolts (16 m/s).

**Fight it:** keep moving sideways; the spread means standing still is what gets
you hit. Kill them before they stack up.

## Warden (Duelist)

Orbits at 9 to 15 m, switching direction now and then. It lunges if you are
within 5.5 m when it engages, otherwise it fires one fast bolt (30 m/s), backing
off slowly if you close in during the wind-up.

**Fight it:** the bolt is aimed where you are when the wind-up ends, so change
direction at that moment. Only its wind-up can be interrupted. Punish the long
recovery with a bash. It is the best health source for its size.

## Hulk (Anchor)

Slow, and holds a post. If you stay out of its 20 m range for 8 s it moves to the
post nearest you. It cannot be staggered, and other enemies walk around it.

- Within 10 m: **Shockwave**, a ring that expands to 11 m at about 16 m/s.
  **Jump it.**
- Farther: **Barrage**, three 2 m sulfur patches in a line across your position,
  which arm after 0.6 s and last 3 s. **Leave the line.** Every third attack is a
  shockwave instead.

**Fight it:** grenades, barrels and the Lance. Bash it during its 2.2 to 2.4 s
recovery.

## Kill rewards

A kill removes the enemy and [heals](combat.md#healing). A large enough final blow
[gibs](combat.md#gibs) the body.

## The wider roster

Every kind is one entry in `enemy/species.rs`.

| Monster | Job |
| --- | --- |
| Skitter | Tiny, comes in numbers |
| Bloater | Walks in and bursts |
| Creeper | Drops from the ceiling |
| Shrike | Flies and shoots from above |
| Tether | Hooks and drags you; bash or break line of sight |
| Sightline | Sniper with a visible aim line |
| Bulwark | Front shield; flank it or use blasts |
| Stitcher | Raises corpses that were not gibbed |
| Nest | Objective target that hatches skitters |
| Ramhound | Charges with its horns |
| Leechling | Small and quick, in numbers |
| Carver | Two blades and a long lunge |
| Kilnback | Lobs fire, slams up close |
| Smelter | Drops fire where you stood |
| Drowner | Hooks you in |
| Frostjaw | Spits from afar, lunges near |
| Slab | Slow wall of plate that charges |
| Mimic | Waits until you are close |
| Wraith | Floats and shoots |
| Cinderwasp, Gasbag, Hookwing, Vulture Engine | Flyers: swarm, drifting bomb, swooper, bomber |

Those who hang back only strike what comes close, and help the rest:

| Monster | Help |
| --- | --- |
| Censer | Fouls the ground it walks |
| Gravecaller | Raises corpses |
| Valve Priest | Gives back shot-off limbs |
| Mender | Heals along a beam that walls break |
| Shellbearer | Halves what those near take |
| Drummer | Drives them faster |
| Lamplighter | Wakes sleepers |
| Puppeteer | Strings others together; its death staggers them |

Parasites crawl to a host, and can be shot on the way:

| Parasite | The host |
| --- | --- |
| Skullcap | Gets up once more; the rider then drops off |
| Spinegraft | Grows a gun |
| Swellworm | Grows larger and tougher |
| Splitlouse | Becomes two |

## Strains

Any kind but a boss or nest may arrive as one, more often with danger. Each
region has its own.

| Strain | Change | Home |
| --- | --- | --- |
| Scorched | Leaves fire | Foundry |
| Drowned | A shock jumps from it to others | Pumpworks |
| Rimed | Ice shell; a heavy hit shatters it | Cold Store |
| Rotten | Leaves gas | Undercroft |
| Ironclad | Plate to shoot through | anywhere |
| Frenzied | Wild below half health | anywhere |

## Reactions

- Cold then a heavy hit: shatter.
- Bile or tar then fire: it burns three times as hard.
- Shock on the drowned: arcs to those near.
- A blast on the chilled: throws shards.

Bosses, one per region, in three stages: Furnace Titan, Drowned Engine, Mother Stitch, The Bellkeeper.

Elites carry up to two visible traits: Plated, Swift, Volatile, Splitting, Slag-blooded, Warded, Pack Leader, Leech.

## See also

[Combat](combat.md) · [Weapons](weapons.md) · [Sectors](sectors.md) ·
[Effects](../presentation/effects.md) ·
[Adding content](../engineering/adding-content.md)

## Rulers

A ruler is assembled when its region is drawn up:

| Part | Choices |
|---|---|
| Body (8) | Furnace Titan, Drowned Engine, Mother Stitch, Bellkeeper, Stormkite, Hivemind, Slag Serpent, the Twins |
| Attacks (4 of 20) | every monster attack, plus spiral, rain, flood, leap, sweep and summon |
| Trick (8) | hearts, shots struck back, dropped roof, soft back, fires to smother, keepers, charging a wall, timed shield |
| Ground (8) | slag, rubble, presses, darkness, gas, cold rings, live floor, brood |
| Turn at half health (8) | splits, flies, sheds plate, wakes the ground, calls help, knits, frenzies, new attacks |

The last four fights are remembered: a new ruler shares at most two of the five
parts with any of them, and never the trick. A player who kept their distance
last time meets one with a way to close it. No trick makes a ruler untouchable.
The war table warns of its trick, ground and turn.
