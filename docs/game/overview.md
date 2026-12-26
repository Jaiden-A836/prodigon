# Game Overview

Prodigon is a single-player, first-person arena shooter in a retro style (see the
[style guide](../quake-style-guide.md)). The player, the Vanguard, fights through
endless numbered sectors. A run ends at death.

## Core loop

```mermaid
flowchart LR
    A[Sector starts] --> B[Three waves]
    B --> C[Sector cleared]
    C --> D[Walk to the override terminal]
    D --> E[Interact]
    E --> A
    B -->|health reaches 0| F[Game over]
```

Inside a fight:

- There is no ammunition. Weapons are limited only by cooldowns.
- There are no health pickups. Killing is the only way to [heal](combat.md#healing).
- [Plating](combat.md#health-and-plating) refills after a short time without damage.
- Kills in quick succession build a [chain](combat.md#chain-and-overdrive) that
  multiplies score and speeds the weapons up.
- Later [sectors](sectors.md) add enemies, mutators and damage.

## Screens

| Screen | What it is | Leaves by |
| --- | --- | --- |
| Main menu | Start, settings, quit | Play, Settings, Quit |
| Intro | Opening sequence, played once per save | Its end, or a skip |
| Playing | The fight | Pause, death |
| Paused | Resume, restart, settings, main menu | Resume, Escape |
| Settings | Audio, quality, controls | Back, to where it was opened from |
| Game over | Cause of death and totals | Restart, main menu |

```mermaid
stateDiagram-v2
    [*] --> MainMenu
    MainMenu --> Intro: Play, first time
    MainMenu --> InGame: Play
    Intro --> InGame
    InGame --> Paused: Escape or lost focus
    Paused --> InGame: Resume or Restart
    Paused --> MainMenu
    InGame --> GameOver: death
    GameOver --> InGame: Restart
    GameOver --> MainMenu
    MainMenu --> Settings
    Paused --> Settings
    Settings --> MainMenu: Back
    Settings --> Paused: Back
```

All transitions go through `transition` in `crates/prodigon/src/flow.rs`; a
request that does not fit the current screen is ignored.

- Every new run starts at sector 1 with full health and plating and clear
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
