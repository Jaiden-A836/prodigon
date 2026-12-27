# UI, HUD and intro

Everything on top of the 3D image is drawn with egui. Code: `ui.rs` and `ui/`,
`flow.rs`, `intro.rs`, `controls.rs`, `settings.rs`.

## Scaling and text

The interface is designed for a height of 720 and scales with the window (never
below half). Text is drawn glyph by glyph from the `font8x8` bitmap font with a
hard drop shadow, so it stays pixelated at any size.

## HUD

```text
SECTOR 01                                                    000100
ARENA NAME                                                   KILLS 4
                           banner / objective     MUTATOR: ...

                                  -+-
                               x4 CHAIN

┌──────────────────────────────────────────────────────────────────────┐
│ PLATING ▮▮▮▮▮▮▮▮▮▮                   [1*] [2] [3]   GRENADE          │
│ HEALTH  ▮▮▮▮▮▮▮▮▮▮▮▮  100  (helmet)   weapon icons   READY           │
└──────────────────────────────────────────────────────────────────────┘
```

| Element | Behaviour |
|---|---|
| Plating gauge | 10 segments, copper; pale while regenerating |
| Health gauge and number | 20 segments; red at 30% or less, sulfur when just healed, with a `+N` |
| Face | portrait of the player, see below |
| Weapon slots | side view of each weapon; selected one in sulfur and marked `*`; a bar shows the cooldown of slow weapons |
| Grenade | `READY` or seconds left |
| Reticle | opens and turns sulfur when a melee execution is in reach |
| Hit and kill marks | diagonal ticks; kills are red and heavier |
| Chain counter | shown from x2, with the time left; becomes `OVERDRIVE` |
| Damage edges | copper for plating, red for health |
| Banner | sector and arena name for 3 s |
| Objective | `CORE RELAY LIVE - REACH THE TERMINAL`, then `[E] OVERRIDE` in reach (shows the bound key) |
| Telemetry | Tab toggles gates, queue, regen timer, position and enemy states |

### Face

A 24 x 24 pixel portrait of the Vanguard's sealed helmet between the gauges and
the weapons, in the steel, rust, leather and olive of the held arms and weapons.
Two lamps behind the visor stand for the eyes.

| State | Look |
|---|---|
| Health above 75 / 50 / 25% / lower | more visor cracks and blood |
| Just hurt | lamps narrow and turn red |
| Recent kill or chain of 3 or more | lamps widen |
| Overdrive | wide sulfur lamps |
| Otherwise | lamps drift from side to side |

The health, plating and grenade readouts sit in bolted iron blocks.

The rules behind health, plating and chains are in [combat](../game/combat.md).

On a mission the HUD adds:

| Readout | Shows |
| --- | --- |
| Corner tags | Stone plates holding the mission name, score and kills |
| Compass | A turning brass band of headings, with the objective's mark and distance |
| Map | The floor around the player, turned to the view; rooms stay dark until found, doors show as bars (red when locked) |
| Notices | Short lines at top left, such as a weapon taken or a room sealing |

Panels and buttons are riveted stone with a bronze rim.

## Screens

```text
Main menu ──Play──> Intro (first time) ──> In game <──> Paused
     │                                        │            │
     └──Settings <────────────────────────────┼────────────┘
                                         Game over ──> Return to base or Main menu
```

| Screen | Contents and keys |
|---|---|
| Main menu | wordmark, Start, Settings, Quit, version. Enter starts |
| Paused | Resume, Restart, Settings, Main menu. Esc resumes. Losing window focus pauses |
| Game over | skull, kills, sector reached, cause of death. Input is ignored for 0.8 s, then Enter, R or Space retries and Esc goes to the menu |
| Settings | three tabs; Apply saves, Back or Esc discards |

The cursor is locked in game and free in menus. Start, Restart and Retry begin a
new run from Sector 1. All transitions are one function, `flow::transition`, with
tests.

## Settings

| Tab | Options (default) |
|---|---|
| Audio | Master (60%), SFX / Combat (75%), Music (30%), Mute |
| Quality | see [rendering](rendering.md#quality-settings) |
| Controls | mouse sensitivity 0.1..4.0 (1.25), key bindings, Reset defaults |

Settings are saved to `settings.json` and progress to `save.json` in the
platform's configuration directory for `prodigon`. `--reset-save` forgets that
the intro was seen. Offscreen runs keep everything in memory.

### Default bindings

| Action | Binding | Action | Binding |
|---|---|---|---|
| Move forward | W | Primary fire | Left mouse |
| Move back | S | Secondary (zoom or alternate) | Right mouse |
| Strafe | A, D | Gun-bash | F |
| Sprint | Left Shift | Grenade | Q |
| Jump | Space | Interact | E |
| Crouch / slide | Left Ctrl | Weapons | 1, 2, 3 |

Binding a key already in use swaps the two actions. Tab and Esc cannot be bound.

## Intro

Plays before the first run and is remembered as seen. Holding Space, Left Shift or
the left mouse button for 0.6 s skips it.

| Time (s) | Stage | Shown |
|---|---|---|
| 0..6 | Cold boot | fade from black, slow push toward the dead terminal |
| 6..12 | Reactivation | the terminal powers up and the conduit pulses; alarm |
| 12..16 | Awakening | first-person view from the floor, eyelids open, the HUD boots |
| 16..20 | Title | the wordmark slams in, then fades |

## Art

The wordmark and death skull are built in `ui/logo.rs` from text art. Panels are
iron plates with bevels and rivets; buttons show a `>` when selected.
