# Monsters

Every monster runs one state machine; species differ in data. The code is
`crates/prodigon-sim/src/enemy.rs` and `enemy/`. Species and their numbers are in
the [roster](roster.md), rulers in [bosses](bosses.md). Looks and poses are in
[models and animation](../../presentation/models-and-animation.md).

| Role | Job | Kill heal | Flinches at |
|---|---|---|---|
| Fodder | Constant pressure | 5 (some small ones 2) | 8 damage |
| Duelist | Demands precision and timing | 30 | 45 damage |
| Anchor | Denies ground | 40 (Nest 30) | 140 damage |
| Support | Helps the others | 30 | 45 damage |

Some species override the flinch threshold.

## Waking

In a mission, monsters start asleep, idle or pacing a patrol until something
stirs them.

| State | Sees you within | Hears a shot within |
|---|---|---|
| Asleep | 9 m | 14 m |
| Idle or patrolling | 22 m | 28 m |

- Any damage wakes one. The Arbalest makes no noise.
- A waking monster's cry rouses unaware ones within 7 m in sight, 0.35 s later.
- Each starts asleep with a 40% chance (raised by mission rules), otherwise idle
  or, for some walkers, patrolling. Rulers, Nests and the hunted quarry are never
  asleep.
- The Veil relic stops them seeing you.

## Movement

| Kind | Behaviour |
|---|---|
| Walk | Runs straight if there is room, otherwise follows the navigation field |
| Hover | Flies 2.6 m above the floor; swoops to 0.4 m to bite or lunge |
| Perch | Hangs from the ceiling until you come within 7 m or it is hurt |
| Rooted | Never moves |

- Duelists circle at 9 to 15 m, switching direction. Supports circle and back off.
- A walking Anchor holds a post. If you stay outside its engage range for 8 s it
  takes the post nearest you.
- A shooter on high ground stays there while it can see you.
- A roused walker with no way to you and no sight of you for 8 s returns to its
  post, so a room can always be cleared.
- Wading slows monsters to 72%.

## State machine

```mermaid
stateDiagram-v2
    [*] --> Idle
    Idle --> Approach: engaged
    Approach --> Execution: wind-up complete
    Execution --> Recovery
    Recovery --> Cooldown
    Cooldown --> Idle
    Approach --> Recovery: staggered
    Execution --> Recovery: staggered (fodder)
```

| State | Behaviour | Your opening |
|---|---|---|
| Idle | Holds, circles or walks to its post | Free shots |
| Approach | Closes to commit range, then winds up | Interrupt it |
| Execution | Attacks along an aim locked when the wind-up ended | Sidestep |
| Recovery | Stands still | Melee does double damage |
| Cooldown | Faces you, does nothing | Free shots |

- An enemy engages only if its room's fight has begun.
- The attack follows the distance while approaching and locks when the wind-up
  starts, which is also when its sound plays. Wind-up continues once started.

## Attacks

| Attack | Commit range | Wind-up | Active | Recovery | Damage | What happens |
|---|---|---|---|---|---|---|
| Bite | 4.2 m | 0.24 s | 0.34 s | 0.45 s | 8 | Pounce at 11 m/s |
| Spit | 13 m | 0.3 s | 0.36 s | 0.5 s | 4 each | Three loose shots at 16 m/s |
| Bolt | 18 m | 0.9 s | 0.15 s | 1.5 s | 24 | One shot at 30 m/s |
| Lunge | 5.5 m | 0.7 s | 0.3 s | 1.4 s | 20 | Dash at 18 m/s |
| Shockwave | 10 m | 1.7 s | 0.7 s | 2.4 s | 30 | Ring out to 11 m; jump it, or get behind a wall |
| Barrage | 17 m | 1.5 s | 0.5 s | 2.2 s | 14/s | Three 2 m patches across you; arm 0.6 s, last 3 s |
| Burst | 2.6 m | 0.7 s | 0.1 s | 0.2 s | 60 blast | The body explodes (4 m); you take half |
| Glob | 20 m | 0.7 s | 0.2 s | 0.8 s | 10 | Slow shot, 9 m/s |
| Hook | 14 m | 0.85 s | 0.5 s | 1.4 s | 8 | Drags you in if it can see you |
| Snipe | 40 m | 1.2 s | 0.15 s | 1.6 s | 34 | Shot at 90 m/s |
| Slam | 4.5 m | 0.9 s | 0.4 s | 1.6 s | 22 | Ring out to 5.5 m |
| Raise | 30 m | 1.5 s | 0.2 s | 1 s | — | A corpse within 12 m gets up as a Gnasher |
| Hatch | 18 m | 1 s | 0.2 s | 0.5 s | — | Two Skitters; no more than 6 per room |
| Volley | 30 m | 1.1 s | 0.6 s | 1.2 s | 10 each | Three fans of seven shots |
| Charge | 22 m | 1 s | 0.9 s | 1.8 s | 30 | Runs you down at 14 m/s |
| Spiral | 30 m | 1.2 s | 1 s | 1.4 s | 9 each | Two turning streams of 18 shots |
| Rain | 35 m | 1.3 s | 0.3 s | 1.8 s | 13/s | Seven falling patches about your position |
| Flood | 24 m | 1.5 s | 0.3 s | 2.2 s | 12/s | Two rings of slag patches around it |
| Leap | 20 m | 0.9 s | 0.9 s | 1.6 s | 26 | Jumps at you; 7 m ring on landing |
| Sweep | 28 m | 1 s | 0.7 s | 1.3 s | 10 each | Eleven shots walked across |
| Summon | 30 m | 1.4 s | 0.2 s | 1.2 s | — | Two Ramhounds; no more than 3 |

Damage is before mission rules and [threat](../sectors.md#difficulty).
Spiral, Rain, Flood, Leap, Sweep and Summon belong to rulers. A monster's shot
that hits another monster hurts it and turns it on the shooter for 6 s; it never
kills.

## Reactions to damage

- Every hit pushes (less for heavy monsters) and counts toward a flinch. A flinch
  stalls only an idle or approaching monster.
- A monster thrown into a wall or another one faster than 5 m/s is hurt by it.
- [Stagger](../combat.md#stagger-and-stun) cancels an attack.

## Body parts

Monsters that walk can lose parts; flyers, rulers, parasites and the Nest cannot.
A part comes off once it has taken 35% of full health (head 70%); blasts count
double toward this, and take a leg from underneath, else the arm on that side.

| Lost | Result |
|---|---|
| Head | Dies |
| One leg | 45% speed |
| Both legs | 20% speed |
| Each arm | 20% slower |
| Right arm (upright) | No Bolt, Snipe or Hook |
| Left arm (upright) | No Lunge or Slam |

An upright monster that loses the arm for an attack charges instead. A Warden
with one arm left uses the other weapon.

## Strains

Any kind except rulers and Nests can arrive as a strain. The chance is
10% + 5% per danger level (up to 8), plus mission rules. 60% are the area's own
strain; Frenzied can appear from danger 2 and Ironclad from danger 3.

| Strain | Effect | Home |
|---|---|---|
| Scorched | Leaves fire as it walks and where it dies | Foundry, Ash Fields |
| Drowned | A Shock core hit arcs to up to 3 nearby for half damage | Pumpworks |
| Rimed | Ice shell worth 30% health; a blast or 40+ damage shatters it | Cold Store |
| Rotten | Leaves gas where it dies (2.6 m, 5 s) | Undercroft, Hospital |
| Ironclad | Plate shell worth 50% health | Cathedral |
| Frenzied | Below half health: 50% faster, half the cooldown | — |

While a shell lasts, only 30% of a hit reaches health. A region's
[condition](../missions.md) can replace its home strain.

## Elites

From danger 2, a monster of cost 2 or more has a (danger − 1) × 6% chance to be
an elite with one trait, two from danger 4. Elites have 50% more health and heal
twice as much. Flyers are never Warded.

| Trait | Effect |
|---|---|
| Plated | Takes 65% from anything but blasts |
| Swift | 35% faster |
| Volatile | Explodes on death (4 m, 60) |
| Splitting | Leaves two Skitters |
| Slag-blooded | Leaves slag where it falls |
| Warded | Takes no damage until a bash, stagger or blast breaks it |
| Pack Leader | Fodder within 9 m move 25% faster |
| Leech | Regains 30 health when its bite, lunge or charge wounds you |

A **nemesis** is the monster that killed you and kept your best weapon: at least
200 health and three times its own, with Plated, Swift, Leech or Volatile. Left
for three areas it becomes "Your Old Body", a Carver.

## Status effects

| Effect | From | Result |
|---|---|---|
| Burn | Burning core, Furnace, Kindling | Damage twice a second |
| Slow | Cold core, Frost Bellows, Frostbite, Cold Flask, Tar Jar | Half speed |
| Weak | Bile core, Tar Jar, Branding | Takes 25% more |

- A direct hit of 50 or more on a slowed target **shatters**: +75%.
- Fire on a weakened target burns three times as hard and ends the weakness.
- A blast on a slowed target throws 25 damage to up to 3 nearby.

## Death

A large final blow [gibs](../combat.md#gibs) the body. Other bodies stay and can
be raised, except Anchors, Skitters and Nests.

## See also

[Roster](roster.md) · [Rulers](bosses.md) · [Combat](../combat.md) ·
[Weapons](../weapons.md) · [Missions](../missions.md) ·
[Levels](../levels.md) · [Effects](../../presentation/effects.md) ·
[Adding content](../../engineering/adding-content.md)
