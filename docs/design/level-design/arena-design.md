# Arena Design

> Superseded in part: the built game is described in [missions](../../game/missions.md).

Rules for building the rooms. The arenas that exist are described in
[sectors](../../game/sectors.md); how to add one is in
[adding content](../../engineering/adding-content.md).

## What a room must do

- Offer a loop. The player should be able to keep moving forward without backing
  into a corner.
- Break sightlines without hiding the whole fight: cover is something to move
  around, not to sit behind.
- Give each role somewhere to do its job.

| Role | Wants | Room answer |
|---|---|---|
| Fodder | open approach from several sides | two or more entry points |
| Duelist | a lane with room to strafe | long sightline with side cover |
| Anchor | a space worth denying | a choke or a centre the player wants |

## Hazards and tools

- A hazard must be visible before it can hurt.
- Explosive barrels belong where an enemy is likely to pass, not where the player
  is forced to stand.
- Slag and other floor damage punishes a lazy route and never blocks the only one.

## Reading the space

- Light marks what matters: exits, the terminal, hazards.
- Accent colours are for gameplay only.
- Spawns happen away from the player and announce themselves.

## Arena ideas not yet built

| Name | Hook |
|---|---|
| Foundry line | moving crucibles that open and close lanes |
| Flooded pump room | slag rises between waves and shrinks the floor |
| Lift shaft | a platform that travels while waves board it |
| Cold storage | rows of hanging racks that break line of sight |
| Relay core | a ring around the objective, with the Anchor in the middle |

Some parts exist already: crucibles and racks that can be shot down, flooded
rooms and lifts.

## Vertical play

Mission [levels](../../game/levels.md) have stairs, ledges, walkways, lifts, jump
pads and water. The Pit arenas are still mostly one level. Monsters take stairs
and drop off ledges but do not jump.
