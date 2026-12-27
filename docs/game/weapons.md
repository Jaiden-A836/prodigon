# Weapons

Sixteen weapon types, built from parts. No ammunition: rhythm and range are the only limits.
Defined in `crates/prodigon-sim/src/weapons/`.

You carry four: the Stub pistol and three chosen at the [armory](missions.md#the-base).

## Types

| Type | Job | Secondary | Damage | Cooldown | Range |
| --- | --- | --- | --- | --- | --- |
| Stub | Reliable starter | Fan the hammer | 22 | 0.3 s | 45 m |
| Riveter | Steady pressure | Volley | 14 | 0.11 s | 45 m |
| Boiler | Clear close space | Shove | 10 × 11 | 0.75 s | 20 m |
| Lance | Delete one target | Sight | 120 | 1.2 s | 80 m |
| Spiker | Pin them down | Rip spikes | 26 | 0.32 s | 40 m |
| Slag Mortar | Deny ground | Airburst | 55 | 0.95 s | 40 m |
| Ripsaw | Bank shots | Recall | 45 | 0.8 s | 40 m |
| Arc Coil | Thin the crowd | Arc rod | 17 | 0.18 s | 18 m |
| Harpoon | Control the fight | Reel | 80 | 1 s | 45 m |
| Piston Ram | Melee burst | Dash | 85 | 0.6 s | 3.4 m |
| Furnace Hose | Burn groups | Fuel | 7 | 0.1 s | 7.5 m |
| Lodestone | Turn their fire | Catch | 30 | 0.35 s | 40 m |
| Limpet | Set traps | Detonate | 70 | 0.7 s | 30 m |
| Toll | Break wind-ups | Peal | 45 | 1.4 s | 14 m |
| Choir | Send helpers | Recall | 14 | 0.9 s | 30 m |
| Crucible | End the room | None | 40 | 2 s | 60 m |

## Later types

Unlocked three at a time after the first boss. Head hits count double for the
Lance, Harpoon, Longnail, Arbalest and Split Prism.

| Type | Fire | Alternate |
|---|---|---|
| Twinspit | One barrel | The other, held on its own trigger |
| Flare Pistol | Burning flare that marks | Every mark goes up at once |
| Coachlock | One vast shot | From the hip, throwing you back |
| Ticket Punch | Punches a hole | Cashes them in; a full card pays far more |
| Thresher | Spins up hotter and faster, slows you | Vents the heat as steam |
| Steam Drill | Bores through shields and plate; boils over | Lunge |
| Doorknocker | Throws you as well as them | Both barrels |
| Shrapnel Fan | Flat, wide cut | Full circle |
| Frost Bellows | Chills, then freezes solid | Shatters the chilled |
| Gib Hopper | Harder when loaded; kills load it | Spews the lot |
| Longnail | Hold to drive, release to fire | Sight |
| Arbalest | Silent: wakes nobody | Pinning bolt |
| Split Prism | Beam forks onto marked monsters | Marks |
| Stovepipe | Rocket | Held: steers it |
| Anvil | Drops a weight on the spot looked at | Three in a row |

## Parts

A generated weapon has a barrel, an action, a core and sometimes a twist. Parts change behavior and show on the model. The name is built from them.

### Barrel

| Part | Effect |
| --- | --- |
| Long | Reaches further |
| Sawn | Hits harder, short and wide |
| Split | Two weaker lines |
| Rifled | A little harder, a little slower |
| Vented | Faster, softer |
| Heavy | Much harder, much slower |
| Crooked | Shots bend toward enemies |
| Choked | Tight and true |

### Action

| Part | Effect |
| --- | --- |
| Quick | Faster, softer |
| Weighted | Slower, harder |
| Burst | Three at a time |
| Wind-Up | Speeds up while held |
| Hair-Trigger | Fast and loose |
| Pressure | Hold, then let go |
| Alternating | Every second shot is heavy |
| Kill-Fed | Kills reset it |

### Core

| Part | Effect |
| --- | --- |
| Plain | Nothing added |
| Burning | Sets them alight |
| Shock | Sometimes stuns |
| Bile | They take more damage |
| Magnetic | Pulls them together |
| Cold | Slows them |
| Blast | Splashes nearby |
| Blood | Kills heal more |

### Twist

| Twist | Rule |
| --- | --- |
| Final Word | Every fifth shot explodes |
| Slag Wake | Kills leave burning slag |
| Skyfall | Double damage in the air, and it kicks |
| Patience | Misses feed the next hit |
| Hammerhand | Bashing readies the secondary |
| Executioner | Double against the recovering |
| First Blood | Harder against the unhurt |
| Last Stand | Harder when you are dying |
| Leeching | Overkill heals |
| Echo | Every fourth hit lands twice |
| Ricochet | Shots bounce once more |
| Splinter | Kills throw shrapnel |
| Stutter | Every tenth shot comes in three |
| Momentum | Speed is damage |
| Skidfire | Fires faster while sliding |
| Greed | Kills hasten the secondary |
| Magpie | Kills hasten the next shot |
| Thunderclap | Kills stun the crowd |
| Wardbreaker | Ignores wards, shields and plate |
| Gravedigger | Nothing it kills gets up |
| Shared Pain | Hits spill onto the pinned |
| Marked | The last one hit takes more |
| Crowdbreaker | Harder the more there are |
| Long Shot | Harder the further away |

## Melee

One weapon, taken up at the Quartermaster. Three blows in a row make a combo and
the third finishes: Fists throw, the Hammer shakes the floor all round, the
Cleaver cuts three times as deep, the Shock Pike stuns. The Chain Hook drags
whatever it reaches.

## Grenades

One kind carried; none until the first area is won. Frag, Slag Pot, Cold Flask,
Arc Web, Vacuum, Tar Jar, Bell, Madness, Bloodletter, Ward (stops shots), Blink
(you arrive where it lands) and Jarred Parasite (one monster takes your side).
Each has its own cooldown of 6 to 20 seconds.

## Sight

| Sight | Effect |
|---|---|
| Ring | Tighter shots |
| Scope | More range and accuracy, slower to bring up |
| Weak-point lens | Head hits do 35% more |
| Heat lens | Burning targets take 25% more |

## Stock

| Stock | Effect |
|---|---|
| Padded | Far less kick |
| Braced | Steadier and more accurate, slower to swap |
| Folding | Swaps fast, kicks more |
| Light | Faster swap and fire, looser shots |

## Stats

Damage, fire rate, range, accuracy, stability (kick) and handling (swap time).
Each copy rolls a little either side of its type, and parts move the bars.

## Rarity

| Grade | Parts it can carry | Damage |
|---|---|---|
| Trash | 1, and one stat is bad | 90% |
| Common | 2 | 100% |
| Uncommon | 3 | 104% |
| Rare | 4 | 108% |
| Epic | 5 | 112% |
| Legendary | 6 (named guns) | 116% |
| Mythical | 6 | 120% |

Mark 1 to 5 adds a little damage each. Weapons from older saves keep their parts:
Plain, Worked, Forged, Cursed and Named load as Common to Legendary.

## The bench

Parts are items. An area brings one home, plus one for each optional job, and
the Quartermaster sells four (six with Fine Tools) that change each trip. At the
Workbench parts move freely between the shelf and a gun, up to its grade's
limit; a loose part breaks into a quarter of its price. A weapon can be raised a
grade at a time up to Epic. Named guns are left as they are.

## Shared rules

- Each slot keeps its own cooldown.
- A [bash](combat.md#bash) briefly blocks firing.
- While carrying a core, the secondary button drops it instead.

## See also

[Combat](combat.md) · [Monsters](monsters.md) · [Missions](missions.md)
