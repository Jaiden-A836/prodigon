# UI and HUD

Everything on top of the 3D image is drawn with egui. Code: `ui.rs` and `ui/`,
`flow.rs`, `controls.rs`, `settings.rs`, `saves.rs`. The opening film has its own
page: [intro](intro.md).

## Scaling and text

The interface is designed for a height of 720 and scales with the window (never
below half). Text is drawn glyph by glyph from the `font8x8` bitmap font with a
hard drop shadow, so it stays pixelated at any size. Panels and buttons are
bolted stone and iron with bevels and rivets; the wordmark and death skull are
built in `ui/logo.rs` from text art.

## Screens

```text
Main menu ──Play──> [Intro] ──> In game <──> Paused
   │  │                          │  │  │
   │  └─ Saves, Settings <───────┼──┼──┴── (also from Paused)
   │                             │  └──> Station panel ──> In game
   │                             ├──> Debrief ──> base
   │                             └──> Game over ──> base or Main menu
```

| Screen | Contents and keys |
|---|---|
| Main menu | wordmark, version, Play (the last slot), Saves, New War, Settings, Quit. Enter plays |
| Paused | Resume, Saves (in the base) or Abandon (elsewhere), Settings, Main menu. Esc resumes. Losing window focus pauses |
| Settings | three tabs; Apply saves, Back or Esc discards |
| Saves | see [saves](#saves). Esc goes back |
| Station panel | see [stations](#station-panels). Esc goes back |
| Debrief | "Back alive": iron, newly available weapon types, parts, any weapon taken back, and a weapon to take for the wall. Esc goes back |
| Game over | skull, kills, sector reached (or "what you carried is lost" on a mission), cause of death; Return to base or Main menu |

Game over ignores input for 0.8 s, then Enter, R or Space returns to base and Esc
goes to the menu. Abandon drops the checkpoint and returns to the base. The
cursor is locked in game, hidden in the intro and free in menus. All transitions
are one function, `flow::transition`, with tests.

## HUD

The bottom bar holds, left to right:

| Element | Behaviour |
|---|---|
| Plating gauge | 10 segments, copper; pale while regenerating and briefly when full again. Never numbered |
| Health gauge and number | 20 segments; red at 30% or less; sulfur when just healed, with a rising `+N` |
| Face | see below |
| Weapon slots | four, each with a side view and name; the selected one is sulfur and marked `*`; empty slots show only the number |
| Grenade | the grenade carried, with `READY` or seconds left; `NO GRENADE` if none |

Slot extras: a strip shrinks while a weapon slower than 0.4 s recovers; a bar
along the top shows the heat of the Thresher and Steam Drill or the charge of the
Longnail; the Crucible shows kills toward its charge and the Gib Hopper the
number loaded.

Over the view:

| Element | Behaviour |
|---|---|
| Reticle | opens and turns sulfur when a melee execution is in reach |
| Hit and kill marks | diagonal ticks; kills are red and heavier |
| Damage edges | copper for plating, red for health |
| Washes | red for damage, amber for a burst heal |
| Underwater | a teal wash while the eye is below the water |
| Relic | its name and seconds left, above the bar |
| Captions | a speaker's name and line near the bottom, for 5 s, wrapped at 52 letters |
| Radio | a speaker's name and words near the top, on missions |
| Telemetry | Tab toggles gates, queue, regen timer, position and enemy states |

### Face

A 32 x 32 pixel portrait of the Vanguard between health and the weapons: the
player's own head and shoulders, scarred, heavy-necked and broad, under an open
iron helm, in the same skin, leather and riveted plate as
[the hands](../quake-style-guide.md#the-players-hands).

| Animation | When |
|-----------|------|
| Breathing | Always; quicker below 50% health |
| Eyes sweep, blink | Always |
| Lip curls | Every 7 s while calm |
| Head ducks, teeth clench | Firing |
| Head snaps aside, eyes shut | Hurt |
| Open snarl, eyes wide | Kill |

It bleeds more at 75%, 50% and 25% health; below 25% the helm splits and the eyes
redden. The rules behind health and plating are in
[combat](../game/combat.md).

### Arena runs

In the pit, stone tags show `SECTOR NN`, the arena name, kills and any mutator.
The sector banner shows for 3 s. Once cleared, `CORE RELAY LIVE - REACH THE
TERMINAL` appears, then `[E] OVERRIDE` in reach (with the bound key).

### Base

The top line names the next mission (hidden during the arrival). Near a station
or a person, a prompt shows the interact key and their name.

### Missions

| Readout | Shows |
|---|---|
| Objective | the current step and count, numbered when the mission has stages; `DONE - GET TO THE GATE` |
| Compass | a brass band of headings with the objective's mark and distance |
| Optional work | listed under the compass, marked `+` when met |
| Map | the floor around the player, turned to the view |
| Under the compass | drill progress, `CHARGES BLOW IN N`, or the name of the quarry |
| Boss bar | name and health of an awake boss |
| Notices | up to four short lines at top left, each for 3.5 s |
| Prompt | what the interact key would do |

On the map, rooms stay dark until they or a neighbour are entered (the
Cartography upgrade also shows treasure rooms). Higher floor is lighter, lower
darker, slag rust. Doors are bars: bone, red when locked, sulfur when they need
the key. Objectives off the map wait at its rim.

## Station panels

| Station | Panel |
|---|---|
| Mission Table | the whole screen, see below |
| Slipgate | the chosen mission and carried weapons; Step through |
| Armory | three carried slots and the wall; hang up, carry, or break into iron |
| Workbench | raise a weapon's grade, fit, remove or scrap parts |
| Quartermaster | tabs for Weapons, Parts, Kit (melee and grenades), Suit (modules, two worn) and People; permanent improvements beside them |
| Firing Range | summon anything you have killed; clear the range |
| The Pit | Drop in: endless waves |
| Trophy Hall | missions, rulers, deaths, kills, weapon types and monsters slain |

The Mission Table is a war map on hide with one strip per region, its condition
and any event. Missions are pins stamped by objective with red danger pips;
rulers are larger red pins, and finished regions read `BROKEN`. Clicking a pin
fills the sheet: danger, pay, mutator, event, hunter, side work and reward. The
table also offers wagers and the daily war and, as the campaign advances, the
choice of how the war turns, the heart and the endings.

## Saves

Each game is its own file in `saves/`, listed six to a page with missions
cleared, place, time played and date. A chosen slot can be loaded, renamed,
copied or deleted; opened from the pause menu in the base it can also be written
over, or saved as new. Deleting and overwriting ask to be pressed twice.
`--reset-save` starts a new war without touching any slot.

## Settings

| Tab | Options (default) |
|---|---|
| Audio | Master (60%), SFX / Combat (75%), Music (30%), Mute |
| Quality | see [rendering](rendering.md#quality-settings) |
| Controls | mouse sensitivity 0.1..4.0 (1.25), key bindings, Reset defaults |

Settings are saved to `settings.json` in the platform's configuration directory
for `prodigon`, with `saves/` beside it.

### Default bindings

| Action | Binding | Action | Binding |
|---|---|---|---|
| Move forward | W | Primary fire | Left mouse |
| Move back | S | Secondary (zoom or alternate) | Right mouse |
| Strafe | A, D | Gun-bash | F |
| Sprint | Left Shift | Grenade | Q |
| Jump | Space | Interact | E |
| Crouch / slide | Left Ctrl | Weapons | 1, 2, 3, 4 |
| Dash | V | Grapple | G |

Binding a key already in use swaps the two actions. Tab cannot be bound; Esc
cancels a binding.
