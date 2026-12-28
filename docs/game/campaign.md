# Campaign

Source: `crates/prodigon-sim/src/campaign.rs`, `world.rs`, `turmoil.rs` and
`checkpoint.rs`, and `crates/prodigon/src/campaign.rs`.

## The loop

Pick an area at the war table, walk through the slipgate, finish the
[mission](missions.md), leave by the gate, and take a weapon and Black Iron back
to [the Bastion](base-and-story.md).

## The war

The war stands on a front of three regions, drawn from the seven places. Each
region has a place, a condition, a generated name and a tree of four to six
areas. The last area is the ruler's. Finishing an area opens what follows it.
Breaking the ruler closes the region. Fronts follow from the save's seed.

The table offers every open area on the front. An area stays the same however
long it waits, apart from what events, wagers and the war add.

Danger is `1 + front + layer / 2`, plus 1 for a ruler's area, kept between 1 and
5. `front` counts from 0 and `layer` is the area's depth in its region's tree.

Break two rulers and the war moves on: choose one of three war rules. It stays
in force; past six, the oldest is dropped.

## Conditions

The first front is calm except for its third region. Every region after that
rolls one condition. Each changes the light.

| Condition | Effect besides light |
| --- | --- |
| Ashfall | Monsters arrive mostly scorched |
| Flooded | Mostly drowned |
| Frozen | Mostly rimed |
| Gas | Mostly rotten |
| Blackout | +25% chance to start asleep |
| Burning | Mostly scorched, +15% strains |
| Overrun | 25% more monsters, +25% Black Iron |
| Fog | None |

## War rules

"Harm" is damage you take. Percentages add up across rules, and no factor goes
below half or above double. Monster health never rises by more than half.

| Rule | Worse | Better |
| --- | --- | --- |
| Feral | Monster speed +12% | Healing from kills +30% |
| Thin Air | Harm +10% | Gravity -25% |
| Long Night | Harm +8% | Sleeping chance +30% |
| Iron Skin | Monster health +20% | Iron +35% |
| Swarm | Monsters +30% | Grenade wait -30% |
| Blight | Strains +25% | 1 extra part |
| Famine | Healing -30% | Gun damage +15% |
| Glass | Harm +25% | Monster health -20% |
| Heavy World | Gravity +20% | Melee damage +60% |
| Greed | Monsters +20% | 1 more weapon choice |
| Frenzy | Monster speed +20% | Kill rush lasts 80% longer |
| Scarcity | Iron -25% | Monster health -20% |
| War Footing | Harm +15% | 1 part and 1 choice |
| Restless | Sleeping chance -30% | Iron +25% |
| Bruisers | Monster health +30% | Monsters -25% |
| Vermin | Monsters +35% | Monster health -25% |
| Zeal | Grenade wait +40% | Gun damage +18% |
| Butchery | Gun damage -10% | Melee damage +120% |
| Embers | Strains +20% | Healing +25% |
| Tithe | Iron -20% | 1 part and 1 choice |
| Siegecraft | Harm +12% | Grenade wait -40% |
| Lull | Monster health +15% | Sleeping chance +25% |
| Quicksilver | Monster speed +15% | Monster health -18% |
| Warlords | Monster health and numbers +15% | Iron +60% |

## The end of the story

Four fronts tell the [story](base-and-story.md#story). On the fourth, breaking
two rulers opens the Heart instead of a war rule. The Heart is a danger 5 boss
fight in the Undercroft that pays 1000 iron. Beating it offers three endings.
Each sets the first rule of the next war, which then has no end.

| Ending | Rule |
| --- | --- |
| Seal the Pit | Lull |
| Break It | Scarcity |
| Take the Chair | Warlords |

## Events

After the second area, one event runs on the front, sometimes two (35% of the
time). Events last two to four steps, where a step is an area finished, and one
more in a guarded region. An event settles on the first open area in its region,
and finishing that area answers it. An event that runs out scars the region
unless a guard is posted there. Each scar (up to three) adds 10% monsters;
answering an event there removes one.

| Event | Effect on the area |
| --- | --- |
| Siege of the Bastion | Fought at home instead: see below |
| The Walker | A ruler fight; 1 more weapon choice, iron +50% |
| Pit Storm | Strains +30%, 2 more choices |
| Refugee Column | Adds the rescue job, iron +25%; 2 more survivors |
| Plague | A parasite for every seventh monster; 2 more parts |
| Civil War | Monsters +25% and they feud; iron +25% |
| Blackout | Blackout condition; iron +40% |
| Iron Convoy | Iron +100% |
| Falling Star | 3 more parts |
| The Hunt | Elite chance +25%, iron +50%, 1 more choice |

A siege is four waves through the slipgate into the great hall. Each wave holds
`4 + danger + 2 × wave` monsters, and posted guards shoot at them.
Lifting one over a ruler's area leaves the ruler still to fight.

## Wagers

Take up to three at the war table. Each makes the next areas harder and improves
the weapons offered. They clear when an area is finished or you die.

| Wager | Cost |
| --- | --- |
| More of them | Monsters +35% |
| You are frail | Harm +30% |
| More elites | Elite chance +25% |
| No recall | Death is not undone |

## Recruits

Survivors brought home can be trained at the quartermaster for 120 iron, six at
most.

| Post | Effect |
| --- | --- |
| Guard (one region) | No scars there, events last longer, shoots in a siege |
| Scout | +10% chance monsters start asleep, each |
| Forge | Parts 10% cheaper each, 40% at most |

## The nemesis

When you die, the nearest living monster takes your best carried gun (never the
insured one), if no nemesis already has one. It waits in one of the open areas
with at least three times normal health and one extra trait. Kill it and leave
the area alive to get the gun back a grade better, up to Epic. After three areas
without you, it wears your old body.

## Daily war

One area a day, drawn from the date, at danger 3 with the pistol and three set
Rare weapons. Nothing is paid and nothing is lost. The day's best time is kept.

## Black Iron and rewards

| Source | Iron |
| --- | --- |
| Body | 1, 2 or 5 by kind; 40 for a ruler |
| Finished step | 60 + 30 × danger |
| Finished area | 100 + 50 × danger, +150 for a ruler |
| Each side job | 50 + 20 × danger |

The area and side-job pay are changed by the iron percentages above. Lockers,
false panels and [surprises](levels.md#surprises) add a little more.

The first three missions promise the Riveter, Boiler and Lance. After that you
take one of three weapons. Each side job (up to two) and some rules, events and
the Deep Crates upgrade add choices. More weapon types unlock three at a time
after the fifth area and every second area after it. Parts come home too: one,
plus one for each side job, plus any rule or event bonus. See
[weapons](weapons.md) and [gear](gear.md).

Iron buys plain weapons (80), parts, grades, melee weapons, grenades, suit
modules, training and these upgrades:

| Upgrade | Cost | Effect |
| --- | --- | --- |
| More Racks | 320, then 640 | 12 more rack places each (12 to start) |
| War Coffers | 480 | 25% more iron |
| Deep Crates | 640 | One more reward to choose from |
| Fine Tools | 640 | Six parts for sale, not four |
| Thicker Plate | 480 | +10 plating |
| Quick Bandolier | 480 | Grenade ready 1 s sooner |
| Recovery Chain | 1000 | The gun in slot 2 survives death |
| Surveyor | 240 | The map shows side rooms |

A weapon that does not fit on the racks is broken into iron.

## Death and saving

Once per area the suit pulls you back from death to the last checkpoint: the
start, or where you stood when the last step was finished. The No Recall wager
removes this. Sabotage charges going off kill outright.

A death after that loses the carried weapons (except an insured one) and the
iron gathered since the last finished step. The armory, banked iron, parts,
upgrades and unlocks stay. The pistol is always yours.

- Finishing a step saves the area: progress, position, time spent, side jobs,
  iron, the hunted monster, and which props and relics are used up.
- Quitting to the menu and playing again returns there.
- Choosing Abandon in the pause menu drops the checkpoint and goes home. You
  keep what you set out with.
- The daily war and the Heart are not checkpointed.

Save slots are described in [settings and saves](../guide/settings-and-saves.md).

## See also

[Missions](missions.md) · [Levels](levels.md) ·
[The Bastion and story](base-and-story.md) · [Weapons](weapons.md) ·
[Gear](gear.md) · [Bosses](monsters/bosses.md) ·
[Overview](../guide/overview.md)
