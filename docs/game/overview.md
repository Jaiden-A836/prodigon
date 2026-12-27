# Game Overview

Prodigon is a single-player, first-person shooter in a retro style (see the
[style guide](../quake-style-guide.md)). The player, the Vanguard, takes
[missions](missions.md) from a base, fights through generated levels and brings
weapons home.

## Core loop

```mermaid
flowchart LR
    A[Base] --> B[Choose a mission and weapons]
    B --> C[Fight through the level]
    C --> D[Do the objective]
    D --> E[Ride the lift out]
    E --> A
    C -->|health reaches 0| F[Carried weapons are lost]
    F --> A
```

The endless numbered [sectors](sectors.md) live on as the Pit in the base.

Inside a fight:

- There is no ammunition. Weapons are limited only by cooldowns.
- There are no health pickups. Killing is the only way to [heal](combat.md#healing).
- [Plating](combat.md#health-and-plating) refills after a short time without damage.
- Kills in quick succession build a [chain](combat.md#chain-and-overdrive) that
  multiplies score and speeds the weapons up.
- Higher danger adds enemy kinds, elites, mutators and damage.

## Screens

| Screen | What it is | Leaves by |
| --- | --- | --- |
| Main menu | Start, settings, quit | Play, Settings, Quit |
| Intro | Opening sequence, played once per save | Its end, or a skip |
| Playing | The fight | Pause, death |
| Paused | Resume, restart, settings, main menu | Resume, Escape |
| Settings | Audio, quality, controls | Back, to where it was opened from |
| Station | A base panel; the world is still | Close |
| Debrief | Rewards after a mission, losses after a death | Continue |
| Game over | Cause of death and totals | Restart, main menu |

Play leads to the base. Walking to a station opens its panel; the lift starts the
mission; extraction or death leads to the debrief and back to the base.


All transitions go through `transition` in `crates/prodigon/src/flow.rs`; a
request that does not fit the current screen is ignored.

- Every Pit run starts at sector 1 with full health and plating and clear
  cooldowns, seeded from the system clock.
- Game over ignores input for 0.8 s, then Enter, R or Space restarts and Escape
  returns to the main menu.
- Enter starts from the main menu.
- The mouse is locked while playing and free in menus.

## Controls

Defaults from `crates/prodigon/src/controls.rs`. All actions are rebindable in
Settings; binding a key that is in use swaps the two actions.

| Action | Default | Notes |
| --- | --- | --- |
| Move | W A S D | Walk is the default pace |
| Look | Mouse | Scaled by sensitivity; 0.4× while the Lance sight is up |
| Sprint | Left Shift | |
| Jump | Space | Also clears shockwaves and slag |
| Crouch / slide | Left Ctrl | Press while sprinting on the ground to slide |
| Fire | Left mouse | Hold to keep firing |
| Secondary | Right mouse | Depends on the [weapon](weapons.md) |
| Bash | F | Melee; also shoves barrels |
| Grenade | Q | 5 s cooldown |
| Interact | E | Terminal and barrels |
| Weapons | 1, 2, 3 | Riveter, Boiler, Lance |
| Pause | Escape | Not rebindable |

A tap shorter than one simulation step is still registered.

## Further reading

- Gameplay: [combat](combat.md), [weapons](weapons.md), [monsters](monsters.md),
  [sectors](sectors.md), [tuning](tuning.md)
- Presentation: [rendering](../presentation/rendering.md),
  [models and animation](../presentation/models-and-animation.md),
  [effects](../presentation/effects.md),
  [sound effects](../presentation/sound-effects.md),
  [music](../presentation/music.md),
  [UI and HUD](../presentation/ui-and-hud.md)
- Engineering: [architecture](../engineering/architecture.md),
  [simulation events](../engineering/simulation-events.md),
  [development](../engineering/development.md),
  [testing](../engineering/testing.md),
  [adding content](../engineering/adding-content.md)
