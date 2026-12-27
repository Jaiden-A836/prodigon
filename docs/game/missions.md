# Missions and campaign

Play leads to the base. Pick a mission at the table, arm yourself, fight through a generated level, do the job, step back through the gate, and spend what you brought back.

## The war

The war stands on a front of three regions. Each region is a place, a condition,
a generated name and a tree of four to seven areas; finishing an area opens what
follows it, and the last is the ruler's. Break two rulers and the war moves on:
choose one of three mutators, each with a bane and a boon, which stays in force
(six at most). Later fronts are more dangerous. Everything follows from the
save's seed, so an area is the same however long it waits.

Conditions (Ashfall, Flooded, Frozen, Blackout, Burning, Overrun, Gas, Fog)
change the light and which strain is common; Blackout adds sleepers, Burning
more strains, Overrun more monsters and more Black Iron.

## The base

| Station | Use |
| --- | --- |
| Mission table | Choose a mission |
| Armory | Stored weapons on racks; fill slots 2 to 4 |
| Workbench | Fit and remove parts, raise a weapon's grade |
| Quartermaster | Buy plain weapons, parts and upgrades |
| Range | Try weapons on dummies and monsters you have met |
| Pit | Endless arena waves; nothing won or lost |
| Slipgate | Opens once a mission is marked at the table; walking through starts it |
| Trophy hall | Records |

The base has a vault, a great hall with the slipgate, war table and two
galleries, an armorer's wing, a training yard with the range and the Pit, the
trophy and Pit-shaft room, and a survivors' quarter. Missions end at a gate
too.

More of the base lights up as missions are completed. Weapons fire only on the range.

## Arrival and garrison

A new war opens with a film of how the war came about. The newcomer then wakes
in the vault. Walking out into the hall brings three Gnashers through the
slipgate; putting them down ends the arrival, and it is not played again on that
save. Holding Space skips the film, not the fight.

The other Vanguards walk their rounds, spar, shoot and sit. The use key gets a
line from whoever is near. What they say depends on areas cleared, rulers
beaten and deaths, from the table in `crates/prodigon-sim/src/story.rs`; new
talk is a new row there.

## A mission

Levels are built from a seed out of 48 hand-made rooms, 12 per region. The same seed gives the same level.

| Region | Character |
| --- | --- |
| Foundry | Slag, crushers, crucibles |
| Pumpworks | Water, steam, live fuse boxes |
| Cold Store | Hanging racks, frost, coolant |
| Undercroft | Stone halls, corpse piles |

| Objective | Task |
| --- | --- |
| Relight | Start three generators |
| Purge | Destroy the nests |
| Retrieve | Carry the core out |
| Hunt | Kill a named elite |
| Sabotage | Plant charges and leave before they blow |
| Hold | Defend the drill |
| Boss | Kill the region boss |

## Side objectives

Two or three optional jobs per area (after the first), from twelve in
`crates/prodigon-sim/src/side.rs`: free a survivor, smash a relay, force a
vault, recover a kit, gather name tags, kill a marked elite and so on. Each one
done pays 50 + 20 per danger in Black Iron and improves the weapons offered.

Survivors you free move into the Bastion's quarter.

## Mutators

Atmospheric Venting, Blackout, Low Gravity, Slag Tide, Hunted, Overpressure, Iron Rain, Swarm, Elite Guard, Silence, Brittle, Magnetized.

Each is offered after the fourth mission, more often at higher danger.

## The table

There is a mission in every region, each with its own objective, danger, pay,
bonus and reward. The second table upgrade adds one more. Cold Store and the
Undercroft run one danger higher.

## Levels

Each level is generated from the mission's seed: a main way with side rooms and
loops, rooms of different shapes at different heights, joined by passages with
stairs. Rooms may hold a dais, a raised gallery, a slag pit with a bridge or
columns.

A larger level has a locked door half way along. Its key lies in a room before
it, and picking it up springs an ambush.

Once the objective is done, some rooms already cleared fill again. Those fights
can be run past.

## Campaign

- A boss appears beside the other missions after every fourth mission, and stays
  until beaten.
- Weapons are only won by finishing a mission. The first three each promise the
  Riveter, Boiler or Lance; after that, one of three is chosen.
- Recent region and objective pairs, rooms and mutators are offered less often.

## Death and saving

- Death loses everything carried. The armory, banked iron, upgrades and unlocks stay. An insured weapon survives.
- Each saved game is a file in `saves/`, written by replacing it and keeping one backup.
  Progress from before slots (`profile.json`) becomes the first one.
- Quitting mid-mission returns what you brought, with no scrap found.

## Monsters in a level

Everything is standing in the level from the start: asleep, idle or pacing its
beat. A monster wakes on seeing the player, on hearing a shot, when hurt, or
when a neighbour it can see cries out; sleepers notice far less than the rest.
Woken monsters come looking. A monster shot by another turns on it for a few
seconds, though only the player can finish anything off. One that falls where
it cannot get out, unseen, goes back to where it stood.

## Shape of a level

Halls 36 to 52 m across, with galleries at more than one height and a landmark
(mound, sunken floor, slag causeway or nave, three to a region), have chambers
opening straight onto them through short, wide ways. Smaller rooms never have
more than three ways out, and every level has several loops. The tests in
`crates/prodigon-sim/src/arena/layout.rs` hold these on 500 seeds.

Halls may hold a gantry: a walkway overhead with a stair at one end, a lift at
the other and a jump pad beside it. Monster closets are walled huts whose front
slides away when you come near. Some halls are open to the sky.

## Height and water

Passages climb in real staircases, two 0.4 m treads to a tile, so neighbouring
rooms can sit several metres apart. Galleries run along the walls of most
larger rooms, reached by stairs.

Pumpworks, Cold Store, Undercroft and some halls hold pools and flooded
channels, up to 2.3 m deep and a step deeper with each ring from the shore.
Water over the knees slows everyone. Past 1.3 m you swim: hold jump to rise,
and press it at the surface to kick out.

## Who stands where

Each room buys its monsters from a budget of 3, plus 3 per danger level, plus
its depth (6 at most); halls get half as much again. A level holds roughly 130
to 170. Those that shoot take the high ground first and hold it while they can
see you, heavies take their posts, and some of the small ones wait under water.

## Situations

An area (other than a ruler's gate) is in one of 12 situations, three per
region, listed in `crates/prodigon-sim/src/situation.rs`. Each is three steps
that run in order, each leading further in. Finishing a step is a checkpoint.

## Recall

Once per area the suit pulls you back from death to the last checkpoint. A
second death loses the weapons carried and the iron gathered since that
checkpoint.

## Black Iron

The currency. Bodies give 1, 2 or 5 by kind (40 for a ruler), each step pays
60 + 30 per danger, and finishing an area pays 100 + 50 per danger. It buys
plain weapons, reforging and upgrades; breaking a weapon returns some.


## Checkpoints and quitting

Finishing a step saves the area. Quitting to the menu and pressing play returns
there, past that step. Giving up from the pause menu drops it.

## Scenery

Walls carry gears, pistons, chains, fans, swelling growths, Black Iron veins,
watching eyes and left-behind camps, weighted by region
(`crates/prodigon/src/render/world/scenery.rs`). A room's machinery speeds up
while it is being fought over and stops once the room is taken.

## Surprises

Each area hides one (`crates/prodigon-sim/src/surprise.rs`): a fallen
Vanguard's cache, a trader who patches your suit for 60 Black Iron, a squad
holding out who join the Bastion once their room is cleared, or two packs that
turn on each other when you walk in.

## Body parts and the room

Monsters come apart where they are hit. A Gnasher loses its head, forelegs and
hind legs; an upright monster (Warden, Hulk, Tether, Sightline, Bulwark,
Stitcher) its head, arms and legs; a Retcher or Bloater its legs. Rulers, nests
and flyers stay whole. Losing the head kills. Lost legs slow it to a crawl. A
Warden without its gun arm closes with the blade, one without its blade arm only
shoots, and with neither it can only charge.

Heavy blows throw monsters: into walls, into each other, and onto **spike beds**,
which finish anything knocked onto them and prick whoever walks over them.

## Events, recruits, the nemesis and wagers

From the second area on, one or two events sit on the front for two to four
steps (a step is an area finished): siege, walker, pit storm, refugees, plague,
civil war, blackout, convoy, falling star, hunt. Entering the first open area of
that region answers it; left to run out it scars the region with more monsters.
A siege is fought in the great hall: four waves through the slipgate.

Survivors can be trained at the quartermaster (120 iron, six at most): a guard
stops a region scarring and fights in a siege, a scout means more sleepers, a
smith makes parts cheaper.

Dying hands your best weapon to the nearest monster. It waits in one of the open
areas; kill it to get the gun back a grade better. Left for three areas it wears
your old body.

Up to three wagers (more monsters, frailty, more elites, no recall) can be taken
at the war table for better weapons from the next area.

## Places

A region is one of seven Places: Foundry, Pumpworks, Cold Store, Undercroft,
Cathedral, Ash Fields and Ward House. Each has its own surfaces and lamps, room
names, set pieces, props, two or more situations and a common strain. The last
three also breed a monster of their own: the Chorister (volleys), the Ashwalker
(charges and slams) and the Surgeon (hooks you in).

## Daily war

The war table offers one area a day, drawn from the date, with a fixed pistol
and three weapons. Nothing is at stake and nothing is paid; the best time of the
day is kept.

## Story

Four fronts tell the story: Hold the Line, The Names, The Builders and The
Vault. The radio speaks on arriving in an area and after each step, and people
in the Bastion talk about what the front has uncovered. Breaking two rulers on
the fourth front opens the Heart instead of a new mutator. Beating it offers
three endings, each setting the first rule of the war that follows, which then
runs on without end.
