# UI, HUD and intro

Everything on top of the 3D image is drawn with egui. Code: `ui.rs` and `ui/`,
`flow.rs`, `intro.rs`, `controls.rs`, `settings.rs`.

## Scaling and text

The interface is designed for a height of 720 and scales with the window (never
below half). Text is drawn glyph by glyph from the `font8x8` bitmap font with a
hard drop shadow, so it stays pixelated at any size.

## HUD

```text
SECTOR 01
ARENA NAME                                                   KILLS 4
                           banner / objective     MUTATOR: ...

                                  -+-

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
| Otherwise | lamps drift from side to side |

The health, plating and grenade readouts sit in bolted iron blocks.

The rules behind health and plating are in [combat](../game/combat.md).

The mission table fills the screen: a war map with the Bastion at its centre, a
pin for every mission on offer marked by its objective (a skull for a boss), and
a sheet giving the pick's danger, pay, mutator, bonus and weapon reward.

On a mission the HUD adds:

| Readout | Shows |
| --- | --- |
| Corner tags | Stone plates holding the mission name and kills |
| Compass | A turning brass band of headings, with the objective's mark and distance |
| Map | The floor around the player, turned to the view; rooms stay dark until found, doors show as bars (red when locked, gold when they need the key) |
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

Settings are saved to `settings.json` in the platform's configuration directory
for `prodigon`, and each game to its own file in `saves/` beside it.

## Saves

The main menu offers Play (the slot played last), Saves, New War, Settings and
Quit. The Saves screen loads, renames, copies and deletes slots; opened from the
pause menu in the base it can also write over a slot or into a new one. Deleting
and overwriting ask to be pressed twice. `--reset-save` starts a new war without
touching any slot.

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

A 90 second film, played before a new war's first steps. Holding Space, Left
Shift or the left mouse button for 0.6 s skips it. `intro/cinema.rs` stages it
with the game's own monsters, people and effects on sets built far from the
playing field; the shots, captions and sound cues are tables there.

Vanguards turn to the nearest thing still standing, and lower their guns when
nothing is. Chargers fall short of the line, the dead stop before they reach the
camera, and survivors stay ahead of it until the shot ends.

| Time (s) | Shot |
|---|---|
| 0..11 | the dig over a glowing crack |
| 11..23 | the machine turning |
| 23..35 | the first dead getting up |
| 35..48 | the horde in the streets, survivors running |
| 48..61 | the Bastion's barricade holding |
| 61..72 | the Vanguards' attack |
| 72..82 | a ruler in its lair |
| 82..90 | the gate stirring, under the wordmark |

## Art

The wordmark and death skull are built in `ui/logo.rs` from text art. Panels are
iron plates with bevels and rivets; buttons show a `>` when selected.
