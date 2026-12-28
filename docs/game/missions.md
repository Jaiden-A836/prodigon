# Missions

A mission is one trip into a [generated level](levels.md). Source:
`crates/prodigon-sim/src/mission.rs`, `situation.rs`, `side.rs` and
`director.rs`.

## Structure

An ordinary area runs a situation: three steps in order, each deeper in the
level. A ruler's area, a Walker event and the Heart have one job: kill the boss.
Once the last step is done, walk back through the gate (or use it within 3 m).

## Kinds of step

| Kind | Task | In a three-step situation |
| --- | --- | --- |
| Relight | Use each generator, then survive the fight it starts | 2 |
| Purge | Destroy nests | 2 |
| Retrieve | Pick up the core. While carried it takes your hands; the alternate fire button puts it down | 1 |
| Hunt | Kill a marked Warden (Hulk from danger 2) with two traits. It flees twice, near two thirds and one third health | 1 |
| Sabotage | Set charges, then get out within 150 s. Always the last step | 2 |
| Hold | Start the drill and keep monsters 3.5 m away from it for 45 s of running time | 1 |

## Situations

Names and step labels are the game's own.

| Place | Situation | Steps |
| --- | --- | --- |
| Foundry | Cold Furnace | Relight, Hold, Purge |
| Foundry | Arms Train | Relight, Purge, Retrieve |
| Foundry | Monster Works | Relight, Hunt, Sabotage |
| Pumpworks | Flooded Quarter | Relight, Purge, Retrieve |
| Pumpworks | Poisoned Well | Hunt, Purge, Relight |
| Pumpworks | Broken Dam | Hold, Retrieve, Sabotage |
| Cold Store | Lost Garrison | Relight, Hold, Retrieve |
| Cold Store | The Meat Line | Relight, Purge, Hunt |
| Cold Store | Whiteout | Retrieve, Relight, Hold |
| Undercroft | Silent Bells | Retrieve, Relight, Hunt |
| Undercroft | Open Graves | Purge, Retrieve, Hold |
| Undercroft | False Gate | Hunt, Purge, Sabotage |
| Cathedral | The Last Mass | Relight, Hunt, Hold |
| Cathedral | Stolen Relics | Retrieve, Purge, Sabotage |
| Ash Fields | Signal Fires | Relight, Hold, Hunt |
| Ash Fields | Buried Guns | Retrieve, Relight, Purge |
| Ward House | Quarantine | Retrieve, Hold, Sabotage |
| Ward House | Night Shift | Relight, Purge, Hunt |

## Fights

- Most rooms start when you step in. Halls and the rooms of a Retrieve or boss
  step lock their doors until the waves are dead.
- When the last step is done, every other room you have cleared fills again.
  Those fights can be run past.

## Side jobs

The first mission of a save has none. After that each area offers two or three.
Each pays [iron](campaign.md#black-iron-and-rewards), and the first two add
weapon choices.

| Job | Task |
| --- | --- |
| Rescue | Free the trapped survivor, who joins the Bastion |
| Relay | Smash the signal relay |
| Vault | Force the sealed vault |
| Lost gear | Recover the lost kit |
| Name tags | Bring home three |
| Elite | Kill the marked Warden |
| Secrets | Open the locker and the false panel |
| Slayer | Kill sixty |
| Scavenger | Set off ten props |
| Brawler | Land ten bashes |
| Swift | Leave within 12 minutes |
| Unbroken | Leave without using the recall |

Under the No Recall wager, Unbroken is not offered.
The HUD shows Swift's time left and marks a job FAILED once it cannot be met.

## Mutators

After five areas, a non-boss area may carry one mutator, with a chance of
`danger / 5`.

| Mutator | Effect |
| --- | --- |
| Atmospheric Venting | Gas vents. Has no effect in missions; only the [Pit](sectors.md#mutators) has vents |
| Blackout | The level loses most of its light |
| Low Gravity | Gravity is 45% of normal |
| Slag Tide | Every 7 s, three patches erupt in your room (6 damage per second) |
| Hunted | Every 35 s a Warden is sent after you |
| Overpressure | Every blast is half as wide again |
| Iron Rain | Every 2.5 s, debris falls where you stand |
| Swarm | Room budgets 40% larger; the small monsters have half health |
| Elite Guard | The first monster of each wave is an elite |
| Silence | No warning bells |
| Brittle | Monsters have 67% health; you take 1.5 times damage |
| Magnetized | Enemy bolts bend toward you |

Slag Tide, Hunted and Iron Rain run only while you are in a room other than the
first.

## Contracts

There are none in the game. `contract.rs` is in the source tree but is not part
of the build.

## See also

[Campaign](campaign.md) · [Levels](levels.md) ·
[The Bastion and story](base-and-story.md) · [Combat](combat.md) ·
[Monster roster](monsters/roster.md) · [Bosses](monsters/bosses.md) ·
[Controls](../guide/controls.md)
