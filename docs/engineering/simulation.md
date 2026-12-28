# Simulation

How `crates/prodigon-sim` steps the game. See also
[architecture](architecture.md), [events](simulation-events.md) and
[testing](testing.md).

## Driving it

`SimPlugin` adds the `SimTick` schedule and starts a run at sector 1 with seed 0.
A front end writes `PlayerInput`, runs `SimTick` 60 times a second (`TICK_HZ`)
and reads components, resources and [`SimEvent`](simulation-events.md) messages.

A level is set up with `start_run` (numbered sectors), `start_mission`,
`start_base` or `start_siege`. Each clears out the previous fight and gives the
arena a new id.

## Tick order

The whole chain runs only while the player is alive.

| Step | Systems |
| --- | --- |
| 1 | `advance_time` |
| 2 | `director::signals` |
| 3 | `mission::run`, `base::run`, `garrison::run`, `side::run`, `surprise::run` |
| 4 | `director::run` |
| 5 | `arena::open_doors`, `arena::work_lifts` |
| 6 | `player::movement` |
| 7 | `weapons::arsenal`, `weapons::shots::fly`, `weapons::resolve::linger`, `weapons::resolve::resolve` |
| 8 | `hazards::shove` |
| 9 | `hazards::grenades`, `burst::burst` |
| 10 | `props::run` |
| 11 | `hazards::blasts` |
| 12 | `enemy::stir` |
| 13 | `enemy::support::parasites`, `auras`, `trails` |
| 14 | `boss::rulers`, `turmoil::watch`, `turmoil::siege`, `gear::relics` |
| 15 | `enemy::think` |
| 16 | `shove::run` |
| 17 | `enemy::separate` |
| 18 | `burst::wards`, `hazards::bolts` |
| 19 | `hazards::areas` |
| 20 | `enemy::gib_corpses` |
| 21 | `director::interact` |
| 22 | `player::regenerate` |
| 23 | `latch_input` |

`latch_input` keeps this tick's buttons so the next can tell a press from a hold.

## Randomness and seeds

The simulation is meant to replay: the same seed and inputs give the same run
(`the_same_seed_replays_the_same_run` checks this). Combat randomness comes from
the `SimRng` resource. `seed::stream(seed, label)` gives separate streams from one
seed (layout, loot, relics and so on), so drawing more numbers in one part never
changes another.

| Run | Seed comes from |
| --- | --- |
| Numbered sectors (the Pit) | Passed to `start_run`; the app uses the clock |
| Mission | The offer's `Config::seed` |
| War | The profile's seed, taken from the clock for a new war |
| Daily war | The day number |
| Base | The number of areas completed |

## Physics

Bodies are upright boxes moved by `physics::move_body`:

- Horizontal movement is resolved one axis at a time, so bodies slide on walls.
- A ledge of up to 0.45 m (`STEP_HEIGHT`) is stepped onto if there is room.
- Vertical movement then lands on or bumps into blocks. Height 0 is a floor.
- A body shoved into a block is first pushed out the shortest way.

Blocks are looked up through a grid of 4 m cells.

## Stairs

Levels are grids of 2 m tiles. On a stair tile the uphill half stands one 0.4 m
step higher, below the step height, so it is walked up without jumping.

## Water

Depth is the water surface minus the height of the feet.

| Depth | Effect |
| --- | --- |
| Over 0.3 m | Wading, at 72% speed |
| Over 1.3 m | Swimming, at 55% speed |

While swimming, holding jump strokes upward; a fresh press near the surface leaps
out. Otherwise the player sinks. Entering water while falling fast sends
`Splash`, and landing in water sends no `Landed`.

## Navigation

`NavField` is a flow field toward the player on 1 m cells, shared by pursuing
enemies.

- A cell is open if no fixed block or shut, locked door is within 0.45 m of it
  between step height and 2 m above its surface.
- Enemies go up at most 0.45 m and drop at most 3 m.
- Moves go in eight directions and do not cut corners.
- Walkways do not count as surfaces, so routes run beneath them. No route drops
  onto one from above, and anyone standing on one makes for where it lets off.
  A target on a
  walkway is reached by way of the stair that meets it, and monsters up there
  run straight at it.
- A target off the reachable floor is replaced by the nearest reachable cell.
- Routes are recalculated when the target changes cell or a door moves, out to
  about 300 m.

Props are not part of the field.
