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

## Quality

Plain, Worked, Forged, Cursed-iron (with a twist) and Named. Quality adds behavior. Mark 1 to 5 adds a little damage each.

Named weapons: Widow's Tax, The Long Silence, Sunday Roast, Old Reliable, Nail Choir, Big Mother, The Barber, Stormwife, Undertaker, Baptism, Curfew, Last Psalm.

## Shared rules

- Each slot keeps its own cooldown.
- [Overdrive](combat.md#chain-and-overdrive) shortens cooldowns.
- A [bash](combat.md#bash) briefly blocks firing.
- While carrying a core, the secondary button drops it instead.

## See also

[Combat](combat.md) · [Monsters](monsters.md) · [Missions](missions.md)
