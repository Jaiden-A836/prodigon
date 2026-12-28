# Weapons

31 weapon types, built from parts. No ammunition: rhythm and range are the only
limits. Defined in `crates/prodigon-sim/src/weapons/`. Named guns, curses and the
other gear are in [gear](gear.md).

You carry four: the Stub pistol and three others chosen at the
[armory](base-and-story.md).

## Unlocking

- You start with the Stub.
- The Riveter, Boiler and Lance are each promised by one of the first areas.
- After five areas, then every second area, three more types unlock in the order
  listed below.

## Types

Damage is per pellet, before mark, grade and parts. Head hits count double for
the Lance, Harpoon, Longnail, Arbalest and Split Prism.

### First four

| Type | Job | Damage | Cooldown | Range | Primary | Secondary | Secondary cooldown |
|---|---|---|---|---|---|---|---|
| Stub | Reliable starter | 22 | 0.3 s | 45 m | One shot | Six fast, loose shots | 2.5 s |
| Riveter | Steady pressure | 14 | 0.11 s | 45 m | One shot, automatic | Three shots at once | 0.8 s |
| Boiler | Clear close space | 10 × 11 | 0.75 s | 20 m | 11 pellets; fired in the air it throws you back | 4 damage, throws back and stuns 0.5 s within 5 m | 2 s |
| Lance | Delete one target | 120 | 1.2 s | 80 m | Pierces everything in line | Hold to zoom | — |

### Arsenal of the war

| Type | Job | Damage | Cooldown | Range | Primary | Secondary | Secondary cooldown |
|---|---|---|---|---|---|---|---|
| Spiker | Pin them down | 26 | 0.32 s | 40 m | Spike; holds small monsters 1.6 s | Rips out all spikes: one shot of damage per spike, up to 8 | 3 s |
| Slag Mortar | Deny ground | 55 | 0.95 s | 40 m | Lobbed slag: 3 m blast, then burning floor | Bursts shells in the air | 0.3 s |
| Ripsaw | Bank shots | 45 | 0.8 s | 40 m | Blade that bounces 3 times and returns | Calls the blades back | 0.3 s |
| Arc Coil | Thin the crowd | 17 | 0.18 s | 18 m | Jumps across up to 4, losing 40% each jump | Plants a rod for 8 s that zaps the nearest within 8 m | 7 s |
| Harpoon | Control the fight | 80 | 1 s | 45 m | Sticks in what it hits | Pulls a light target to you (stun 0.8 s), or you to a heavy one | 1.5 s |
| Piston Ram | Melee burst | 85 | 0.6 s | 3.4 m | Cone punch; +50% against a wall; stuns 0.3 s | Dash forward | 1.6 s |
| Furnace Hose | Burn groups | 7 | 0.1 s | 7.5 m | Flame cone; sets alight and lights spilled fuel | Spills fuel (2.6 m, 12 s); flame lights it | 3 s |
| Lodestone | Turn their fire | 30 | 0.35 s | 40 m | Scrap slug | Hold to catch up to 8 enemy shots; release throws them at 1.6× damage | — |
| Limpet | Set traps | 70 | 0.7 s | 30 m | Charge that sticks and bursts after 10 s | Detonates all charges | 0.3 s |
| Toll | Break wind-ups | 45 | 1.4 s | 14 m | Wide cone; stuns 0.6 s | Staggers and shoves everything within 7 m | 6 s |
| Choir | Send helpers | 14 | 0.9 s | 30 m | Hunting skull that lasts 6 s | Skulls return and swallow enemy shots | 1 s |
| Crucible | End the room | 40 | 2 s | 60 m | Slow orb that strikes all in sight within 9 m | None | — |

### Latecomers

| Type | Job | Damage | Cooldown | Range | Primary | Secondary | Secondary cooldown |
|---|---|---|---|---|---|---|---|
| Twinspit | A barrel per trigger | 13 | 0.17 s | 40 m | One barrel | The other barrel, held | 0.17 s |
| Flare Pistol | Mark and burn | 30 | 0.7 s | 40 m | Flare that marks for 6 s | All marked burst into flame (45 damage) | 5 s |
| Coachlock | One vast shot | 170 | 2 s | 45 m | One vast shot | Hip shot, 30% harder and looser, throws you back | 3.5 s |
| Ticket Punch | Stack, then cash | 18 | 0.24 s | 45 m | Punches a hole | Cashes holes: 4 × holes² damage, up to 10 holes | 1.2 s |
| Thresher | Spins up hot | 9 | 0.11 s | 35 m | Spins up hotter and faster; slows you | Vents heat: up to 90 damage within 6 m | 2 s |
| Steam Drill | Bore through plate | 15 | 0.1 s | 4.2 m | Bores through shields and plate; stops when boiling over | Lunge | 2 s |
| Doorknocker | Throws you both | 14 × 8 | 1.1 s | 16 m | 8 pellets; throws you back | Both barrels | 3 s |
| Shrapnel Fan | Cut a wide line | 9 × 14 | 0.9 s | 18 m | Flat, wide cut of 14 pellets | Full circle, 40 damage within 8 m | 4 s |
| Frost Bellows | Freeze, then break | 4 | 0.1 s | 8 m | Slows; 12 hits freeze for 2 s (not rulers) | Shatters the chilled within 10 m, 75 damage | 2.5 s |
| Gib Hopper | Feeds on the fallen | 40 | 0.5 s | 35 m | 50% harder when loaded; each kill loads 3 chunks (12 at most) | Spews all loaded chunks | 2.5 s |
| Longnail | Hold to drive it home | 70 | 0.9 s | 90 m | Hold up to 1.2 s, release: 1× to 2.5× damage | Hold to zoom | — |
| Arbalest | Kills without a sound | 95 | 1.1 s | 45 m | Silent: wakes nobody | Pinning bolt: 20 damage, holds 2.5 s | 4 s |
| Split Prism | Forks onto the marked | 7 | 0.09 s | 30 m | Beam that forks to up to 3 marked | Marks one for 6 s | 0.4 s |
| Stovepipe | Steer the rocket | 90 | 1.3 s | 60 m | Rocket, 3.2 m blast | Held: steers the rocket | — |
| Anvil | Weight from above | 100 | 1.4 s | 35 m | Drops a weight on the spot looked at, 3.2 m blast | Three weights in a row | 6 s |

The Lance and Longnail have no secondary attack; the button zooms. The Lodestone's
catch has no cooldown.

The Crucible fires only after 12 kills have filled it. Its own kills do not count,
and the charge starts empty on each deployment.

## Parts

A gun has up to six slots: barrel, action, core, twist, sight and stock. The name
is built from them. Damage and time between shots are multipliers.

### Barrel

| Part | Effect | Damage | Time | Fits |
|---|---|---|---|---|
| Long | Range ×1.4, spread ×0.6 | 1 | 1 | All |
| Sawn | Range ×0.65, spread ×1.8 + 0.01 | 1.2 | 1 | All but Lance |
| Split | Twice the lines or shots, spread + 0.03 | 0.56 | 1 | Hitscan and projectile types, not Crucible |
| Rifled | — | 1.12 | 1.07 | All |
| Vented | — | 0.88 | 0.85 | All |
| Heavy | — | 1.28 | 1.24 | All |
| Crooked | Shots bend toward enemies | 0.92 | 1 | Hitscan and projectile types |
| Choked | Spread ×0.4 | 0.95 | 1 | Hitscan types with spread |

"Hitscan" types fire instant lines; "cone" types (Ram, Furnace, Toll, Drill,
Bellows) hit an area in front; the Arc Coil chains.

### Action

| Part | Effect | Damage | Time | Fits |
|---|---|---|---|---|
| Quick | — | 0.82 | 0.8 | All |
| Weighted | — | 1.3 | 1.3 | All |
| Burst | Three per trigger | 0.9 | 2.7 | Not Lance or cone types |
| Wind-Up | Time falls from ×1.4 to ×0.8 over 1.5 s held | 0.95 | 1 | Types with cooldown under 0.5 s |
| Hair-Trigger | Spread ×1.3 + 0.008 | 0.95 | 0.9 | All |
| Pressure | Hold up to one cooldown, release: ×0.8 to ×2 | 1 | 1 | Cooldown 0.3 s or more, not Longnail |
| Alternating | Shots alternate ×0.5 and ×1.5 | 1 | 1 | All |
| Kill-Fed | A kill resets the cooldown | 0.92 | 1 | All |

The Crucible takes only Quick or Weighted.

### Core

| Part | Effect | Damage | Not on |
|---|---|---|---|
| Plain | Nothing | 1 | — |
| Burning | 3 s burn, 12% of the hit + 2 per tick | 0.88 | Furnace, Crucible, Mortar |
| Shock | 20% chance to stun 0.5 s (not rulers) | 0.95 | — |
| Bile | Weak for 4 s | 0.86 | — |
| Magnetic | Drags others within 5 m to the target | 0.96 | — |
| Cold | Slow for 2.5 s | 0.92 | — |
| Blast | 35% splash within 2.8 m | 0.85 | Mortar, Limpet, Furnace |
| Blood | A kill heals 5 more | 0.95 | — |

See [status effects](monsters/README.md#status-effects).

### Twist

| Twist | Rule | Restriction |
|---|---|---|
| Final Word | Every fifth shot adds a 3 m explosion at 1.5× damage | |
| Slag Wake | Kills leave slag for 4 s | |
| Skyfall | Double damage in the air, and it kicks you back | |
| Patience | +50% per missed trigger pull since the last hit, up to 5 misses | Not cone types |
| Hammerhand | A melee hit readies the secondary | Secondary cooldown 1 s or more |
| Executioner | Double against a recovering target | |
| First Blood | ×1.6 against the unhurt | |
| Last Stand | ×1.6 below 35 health | |
| Leeching | Kills heal 30% of the overkill, up to 12 | |
| Echo | Every fourth hit lands twice | |
| Ricochet | One more bounce | Hitscan and projectile types |
| Splinter | Kills deal 25 within 4.5 m | |
| Stutter | Every tenth shot comes in three | Not Longnail |
| Momentum | Up to +60% with speed | |
| Skidfire | Fires faster while sliding | |
| Greed | A kill cuts the secondary's wait to 40% | Secondary cooldown 1 s or more |
| Magpie | Kills quicken fire for 2.5 s | |
| Thunderclap | Kills stun everything within 4.5 m | |
| Wardbreaker | Ignores wards, shields and plate, counts as a blast | |
| Gravedigger | Nothing it kills gets up | |
| Shared Pain | Half of each hit also lands on every spiked enemy | |
| Marked | The last one hit takes ×1.35 | |
| Crowdbreaker | +10% per other enemy within 7 m of the target, up to +60% | |
| Long Shot | Up to double, from 8 m to 32 m | Range 15 m or more |

### Sight

| Sight | Effect | Fits |
|---|---|---|
| Ring Sight | Accuracy ×1.3 | Not cone types |
| Scope | Range ×1.3, accuracy ×1.6, handling ×0.75 | Not cone types |
| Weak-point Lens | Head hits ×1.35 | Hitscan and projectile types |
| Heat Lens | Burning targets ×1.25 | All |

### Stock

| Stock | Effect |
|---|---|
| Padded | Stability ×1.6 |
| Braced | Accuracy ×1.25, stability ×1.3, handling ×0.75 |
| Folding | Handling ×1.6, stability ×0.8 |
| Light | Handling ×1.3, fire rate ×1.05, accuracy ×0.85 |

## Stats and grade

Damage, fire rate, range, accuracy, stability (kick) and handling (swap time,
0.22 s at normal). Each copy rolls within ±2% damage, ±5% fire rate, ±8% range
and ±15% on the rest.

| Grade | Parts | Damage | Scrap value |
|---|---|---|---|
| Trash | 1, and one bad stat | ×0.9 | 10 |
| Common | 2 | ×1 | 20 |
| Uncommon | 3 | ×1.04 | 40 |
| Rare | 4 | ×1.08 | 80 |
| Epic | 5; always a twist, 25% cursed | ×1.12 | 160 |
| Legendary | 6 (named) | ×1.16 | 320 |
| Mythical | 6 (named) | ×1.2 | 640 |

Mark 1 to 5 adds 6% damage per step and multiplies scrap value. New weapons take
mark 1 plus one per eight areas finished. Older saves' Plain, Worked, Forged,
Cursed and Named grades load as Common, Uncommon, Rare, Epic and Legendary.

## Getting weapons

A finished area offers three weapons, plus one with Deep Crates, one for each of
the first two optional jobs, and more under some war rules. Grade is Uncommon or
better and rises with danger. The Quartermaster sells a plain gun of any
unlocked type (not the Stub) for 80 Black Iron.

## The bench

- An area brings home one part, plus one per optional job.
- The Quartermaster sells four parts (six with Fine Tools), changing each trip.

| Part | Price | Break-up value |
|---|---|---|
| Barrel, sight, stock | 60 | 15 |
| Action, core | 90 | 22 |
| Twist | 220 | 55 |

Forge recruits take 10% off each, up to 40%. At the Workbench parts move between
the shelf and a gun up to its grade's limit. A gun can be raised one grade at a
time up to Epic, for 60, 120, 240 and 480. Named guns cannot be changed.

## Shared rules

- Each slot keeps its own cooldown.
- [Melee](combat.md#melee) blocks firing for the first 60% of its cooldown.
- While carrying a core, the secondary button does not fire.

## See also

[Gear](gear.md) · [Combat](combat.md) · [Monsters](monsters/README.md) ·
[Base and story](base-and-story.md) · [Missions](missions.md) ·
[Controls](../guide/controls.md)
