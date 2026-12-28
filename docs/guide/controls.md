# Controls

Defaults from `crates/prodigon/src/controls.rs`.

| Action | Default | Notes |
| --- | --- | --- |
| Forward, back | W, S | |
| Strafe left, right | A, D | |
| Look | Mouse | Scaled by sensitivity; 0.4x while a weapon sight is up |
| Sprint | Left Shift | |
| Jump | Space | With Rebound Jets, jump again in the air. Also strokes upward in water |
| Crouch, slide | Left Ctrl | Press while sprinting on the ground to slide |
| Fire | Left mouse | |
| Secondary | Right mouse | Depends on the [weapon](../game/weapons.md) |
| Gun-bash (melee) | F | |
| Grenade | Q | |
| Dash | V | Thrusters shorten the wait |
| Grapple | G | Needs the Grapple module; jump lets go |
| Interact | E | |
| Weapon slots 1 to 4 | 1, 2, 3, 4 | |

See [gear](../game/gear.md) for suit modules.

## Fixed keys

These cannot be rebound.

| Key | Where | Effect |
| --- | --- | --- |
| Escape | In game | Pause |
| Escape | Paused | Resume |
| Escape | Settings, saves, station | Back; while renaming a save, cancel the name |
| Escape | Debrief with nothing to choose | Back |
| Enter | Main menu | Play |
| Enter, R, Space | Death screen | Return to base |
| Escape | Death screen | Main menu |
| Tab | In game | Toggle the telemetry readout |
| Space, Left Shift, left mouse (hold) | Intro | Skip the film |

The death screen ignores input for its first 0.8 s. The game also pauses when the
window loses focus. The mouse is locked while playing.

## Rebinding

Open Settings, then Controls. Click a field and press a key or mouse button.

- Binding an input already in use swaps the two actions.
- Escape, or clicking elsewhere, cancels. Tab cannot be bound.
- **Reset defaults** restores the bindings and mouse sensitivity.
- **Apply / OK** keeps the changes; **Back** discards them.
