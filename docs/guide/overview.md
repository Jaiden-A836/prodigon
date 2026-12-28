# Game Overview

Prodigon is a single-player, first-person shooter in a retro style (see the
[style guide](../quake-style-guide.md)). The player, the Vanguard, takes
[missions](../game/missions.md) from a base, fights through generated levels and brings
weapons home.

## Core loop

```mermaid
flowchart LR
    A[Base] --> B[Choose a mission and weapons]
    B --> C[Fight through the level]
    C --> D[Do the objective]
    D --> E[Leave by the slipgate]
    E --> A
    C -->|health reaches 0| F[Carried weapons are lost]
    F --> A
```

The endless numbered [sectors](../game/sectors.md) live on as the Pit in the base.

Inside a fight:

- There is no ammunition. Rhythm and range are the limits.
- There are no health pickups. Killing is the only way to [heal](../game/combat.md#healing).
- [Plating](../game/combat.md#health-and-plating) refills after a short time without damage.

## Screens

| Screen | What it is | Leaves by |
| --- | --- | --- |
| Main menu | Play, Saves, New War, Settings, Quit | A button |
| Intro | The opening film of a new war | Its end, or a skip |
| Playing | The base, a mission or the Pit | Pause, death, a station, extraction |
| Paused | Resume, Saves or Abandon, Settings, Main menu | A button, Escape |
| Settings | Audio, quality, controls | Back |
| Saves | The list of saved wars | Back, or loading one |
| Station | A base panel; the world is still | Back |
| Debrief | What the mission brought home | Back |
| Game over | Cause of death and totals | Return to base, main menu |

Screen changes go through `transition` in `crates/prodigon/src/flow.rs`; see
[architecture](../engineering/architecture.md#screens).

## Further reading

- Start here: [getting started](getting-started.md), [controls](controls.md),
  [settings and saves](settings-and-saves.md)
- Gameplay: [campaign](../game/campaign.md), [missions](../game/missions.md),
  [levels](../game/levels.md), [base and story](../game/base-and-story.md),
  [combat](../game/combat.md), [weapons](../game/weapons.md),
  [gear](../game/gear.md), [monsters](../game/monsters/README.md),
  [bosses](../game/monsters/bosses.md), [sectors](../game/sectors.md),
  [tuning](../game/tuning.md)
- Presentation: [rendering](../presentation/rendering.md),
  [models and animation](../presentation/models-and-animation.md),
  [effects](../presentation/effects.md),
  [sound effects](../presentation/sound-effects.md),
  [music](../presentation/music.md),
  [UI and HUD](../presentation/ui-and-hud.md),
  [intro](../presentation/intro.md)
- Engineering: [architecture](../engineering/architecture.md),
  [simulation](../engineering/simulation.md),
  [simulation events](../engineering/simulation-events.md),
  [command line](../engineering/command-line.md),
  [development](../engineering/development.md),
  [testing](../engineering/testing.md),
  [adding content](../engineering/adding-content.md)
