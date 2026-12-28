# Settings and saves

## Settings

Open Settings from the main menu or the pause menu. **Apply / OK** applies and
writes the changes; **Back** or Escape discards them.

| Setting | Tab | Choices | Default |
| --- | --- | --- | --- |
| Master volume | Audio | 0 to 100% | 60% |
| SFX / combat | Audio | 0 to 100% | 75% |
| Music | Audio | 0 to 100% | 30% |
| Mute audio | Audio | On, off | Off |
| Display mode | Quality | Windowed, fullscreen (borderless) | Windowed |
| Resolution | Quality | 1280x720, 1600x900, 1920x1080, 2560x1440, 3840x2160 (windowed only) | 1280x720 |
| Field of view (horizontal) | Quality | 60 to 120 | 90 |
| V-Sync | Quality | On, off | On |
| Vertex jitter | Quality | On, off | On |
| Mouse sensitivity | Controls | 0.1 to 4.0 | 1.25 |
| Key bindings | Controls | See [controls](controls.md) | |

## Save slots

Each war is one slot, and there is no limit on slots. New ones are named
`VANGUARD n`. Open **Saves** from the main menu, or from the pause menu while in
the base.

| Button | Effect |
| --- | --- |
| Load | Take up the selected war |
| Save here | Write the current war over the selected slot, which keeps its name |
| Save as new | Write the current war into a new slot |
| Rename | Up to 24 characters; Enter confirms |
| Copy | Duplicate the slot |
| Delete | Remove the slot and its backup |

Save here and Save as new appear only when the screen was opened from the pause
menu. Delete, and overwriting another slot, ask for a second press. The slot in
play cannot be deleted from the pause menu.

A slot that cannot be read is not listed, and its file is never written over. The
saves screen says when a write has failed.

**New War** on the main menu starts a fresh war; existing slots are kept.

## When the game saves

- After leaving a station panel.
- When setting out on a mission, and when a step of its situation is cleared (not
  the daily war or the Heart).
- On death and after a mission.
- When you give up a mission from the pause menu, and when you go to the main
  menu with a war that already has a slot.
- When the arrival is finished.
- When a mission reward is taken or turned down. Until then the save holds it, and
  the report opens again on the next launch.
- When the recall is used.
- When the window is closed, for a war that already has a slot.

At launch the game takes up the slot played last, or else the newest one. **Play**
returns to the last checkpoint of an unfinished area.

## Files

| Platform | Folder |
| --- | --- |
| macOS | `~/Library/Application Support/prodigon` |
| Linux | `~/.config/prodigon` |
| Windows | `%APPDATA%\prodigon\config` |

[`--data <directory>`](../engineering/command-line.md) uses another folder.

| File | Holds |
| --- | --- |
| `settings.json` | The settings above |
| `save.json` | Which slot was played last, updated whenever a slot is taken up |
| `saves/<id>.json` | One saved war |
| `saves/<id>.json.bak` | The copy from before the last write |
| `profile.json` | Progress from before slots; carried into the first slot if there is none, then renamed `profile.json.imported` |

An unreadable slot or settings file falls back to its `.bak` copy. Settings with
no good copy are ignored with a warning and defaults are used.
