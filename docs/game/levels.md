# Levels

Mission levels are grown from a seed: the same seed, size, region and recent
room names give the same level. Source: `crates/prodigon-sim/src/arena/layout.rs`,
`mission.rs`, `surprise.rs` and `props.rs`.

## Layout

- A level has a main way of 10 rooms and 8 side rooms. A save's first mission
  has 7 and 4.
- At least 3 and at most 8 extra passages close loops.
- Every third room on the main way is a hall, 36 to 52 m across with a roof 16
  to 22 m up. Other rooms are 18 to 28 m.
- Rooms other than halls have at most three ways out.
- Outlines are octagons, crosses, rounds, broken or buttressed shapes.
- Half way along the main way is a locked door. The key lies in a room before
  it, preferably down a side way; taking it starts an ambush.

## Features

Halls also have galleries along some walls, and one landmark from their region's three.

| Place | Hall landmarks |
| --- | --- |
| Foundry | Slag causeway, stepped mound, flooded channels |
| Pumpworks | Pool, channels, mound |
| Cold Store | Columned nave, pool, channels |
| Undercroft | Mound, pool, sunken floor |
| Cathedral | Nave, channels, mound |
| Ash Fields | Craters, sunken floor, causeway |
| Ward House | Partitioned wards, channels, causeway |

Other rooms may hold a dais, a gallery, a slag pit with a way over, a pool,
columns, benches, mounds, partitions and crates.

- Half of halls and middle-sized rooms try for a monster closet: a walled hut
  whose front slides away when you come within 7 m. Up to three small monsters
  of the room's fight wait inside, and it also opens once they are all that is
  left.
- Every other hall is open to the sky.

## Storeys

Most halls and tall rooms, and many middle-sized ones, have a second floor
2.8 m up: a three-tile terrace against one end or both, a stair to each, and
walkways leading out from them that you can cross over and pass beneath. A third
of halls try instead for a gantry: a walkway with stairs at one end, a lift at
the other and a jump pad beside it. Ranged monsters take posts up high.

## Height and water

Floors are set in 0.4 m steps, and passages climb and drop by stairs, so rooms
sit several metres apart. Water goes a step deeper with each tile from the
shore, to about 2.3 m. Deeper than 0.3 m you move at 72% speed. Deeper than
1.3 m you swim at 55%: hold jump to rise, and press it at the surface to kick
out.

## Monster placement

Everything stands in the level from the start: asleep, idle or pacing.

- A room's budget is `3 + 3 × danger + depth` (depth counts at most 6), half as
  much again for a hall. War rules and the Swarm mutator change it.
- Danger decides which monsters can appear: each level up to 4 adds a tier.
- A wave holds at most 26 monsters and 2 heavies. Lockdown and generator rooms
  hold two waves, a drill room six.
- From danger 2, monsters costing 2 or more may be elites, with a 6% chance per
  danger level above 1.
- Shooters take high ground, heavies take posts, and some small ones wait under
  water.
- Cathedral, Ash Fields and Ward House add their own monster: Chorister,
  Ashwalker or Surgeon.

| State | Sees you within | Hears shots within |
| --- | --- | --- |
| Asleep | 9 m | 14 m |
| Idle or pacing | 22 m | 28 m |

A monster also wakes when hurt. A waking monster rouses neighbours within 7 m
that it can see. The Arbalest makes no noise. A monster hit by another turns on
it for a few seconds, but only you can finish it off. One stuck out of reach and
out of sight for 8 s goes back to where it started.

## Surprises

Each mission hides one.

| Surprise | What happens |
| --- | --- |
| Cache | Walking to it gives 60 + 30 × danger iron |
| Trader | For 60 iron, full health and plating |
| Squad | Clear the room: 100 iron and one survivor when you get out |
| War | On entering the room, the pack splits and fights itself |

Two relic shrines also sit in side or treasure rooms; see [gear](gear.md).

## Props

Each region weights these differently. Every level has one locker and one false
panel where there is room.

| Prop | What it does |
| --- | --- |
| Barrel | Explodes (5 m, 110 damage) after 20 damage; can be shoved |
| Gas bottle | Takes off when holed and bursts |
| Crates | Cover that breaks |
| Steam pipe | Scalding cloud once holed |
| Coolant | Slows everything within 6 m |
| Fuse box | Leaves a patch of current |
| Crucible | Bursts and spills slag |
| Rack | Comes down with a burst |
| Crusher | Stamps every 3.5 s: 70 damage to monsters, 35 to you |
| Jump plate | Throws you into the air |
| Turret | Shoot it and it fires on monsters for 12 s; it cannot kill |
| Spikes | 200 damage to a monster knocked onto them; 8 to you |
| Corpses | A Stitcher nearby raises Skitters from them |
| Locker | Open for 15 iron |
| False panel | Break for 30 iron |

## Scenery

Walls carry moving machinery and growths that vary by region. It speeds up while
a room is being fought over and stops once the room is taken
(`crates/prodigon/src/render/world/scenery.rs`).

## See also

[Missions](missions.md) · [Campaign](campaign.md) · [Sectors](sectors.md) ·
[Monsters](monsters/README.md) · [Combat](combat.md) · [Gear](gear.md) ·
[Rendering](../presentation/rendering.md)
