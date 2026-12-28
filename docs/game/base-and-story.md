# The Bastion and story

The Bastion is the walkable home between missions. Source:
`crates/prodigon-sim/src/base.rs`, `garrison.rs` and `story.rs`, and
`crates/prodigon/src/ui/stations.rs`.

## Stations

Walk up and press interact.

| Station | Use |
| --- | --- |
| Mission table | Choose an area, wagers, the daily war, the Heart |
| Armory | Fill the three weapon slots beside the pistol; break up weapons (two clicks) |
| Workbench | Fit, remove and break parts; raise a weapon's grade |
| Quartermaster | Weapons, parts, melee and grenades, suit modules, recruits, upgrades |
| Firing range | Call up monsters you have killed, or clear them |
| The Pit | Enter the [sector mode](sectors.md) |
| Slipgate | Once an area is marked, walk through to start |
| Trophy hall | Missions, rulers, deaths, kills, weapon types, monsters slain |

- Weapons are holstered except on the range. You cannot be hurt at home.
- The range has three straw dummies that heal themselves.
- The vault you wake in holds the tanks that raise the dead and the relay that
  carries you back.
- A line at the top of the screen names where to go next, with its distance.
- The base starts half dark, and each finished mission lights another lamp.

## Arrival

On a new save, an opening film plays and you wake in the vault. Walking into the
hall brings three Gnashers through the slipgate. Killing them ends the arrival,
which is not repeated on that save. Holding the skip button (Space, Shift or the
left mouse button) skips the film, not the fight. Stations are unavailable until
the arrival ends.

## The people

Other Vanguards stand, patrol, spar, shoot and sit. Survivors you bring home
settle in the quarter, up to eight shown. Press interact near someone to hear a
line. Each press gives the next one.

| Speaker | Who |
| --- | --- |
| Marshal Vael | Commands; speaks on the radio |
| Ode | Armorer |
| Sorn | Gatekeeper |
| Vanguard | The garrison |
| Survivor | People brought in |

Lines about the current front come first, then newer news. What is available
depends on areas finished, rulers beaten and deaths, from the tables in
`story.rs`.

## Story

| Front | Title |
| --- | --- |
| 1 | Hold the Line |
| 2 | The Names |
| 3 | The Builders |
| 4 | The Vault |
| Later | The Long War |

The radio speaks on arriving in an area and after each step. The Heart and the
three endings are described in [campaign](campaign.md#the-end-of-the-story).

## See also

[Campaign](campaign.md) · [Missions](missions.md) · [Sectors](sectors.md) ·
[Weapons](weapons.md) · [Gear](gear.md) ·
[Getting started](../guide/getting-started.md)
