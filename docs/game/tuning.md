# Tuning reference

Where each gameplay number lives. Paths are under `crates/prodigon-sim/src/`.
After changing one, run the tests and the pacing report
(see [testing](../engineering/testing.md)) and update these docs.

## `tuning.rs`

| Constant | Value |
|---|---|
| `TICK_HZ` | 60 |
| `POLL_EVERY` (distance checks) | 5 ticks |

### `player`

| Constant | Value |
|---|---|
| `HEALTH`, `PLATING` | 100, 25 |
| `REGEN_DELAY`, `REGEN_FILL` | 3.5 s, 0.8 s |
| `RADIUS`, `HEIGHT`, `CROUCH_HEIGHT` | 0.35, 1.8, 1.0 m |
| `EYE_DROP` | 0.18 m |
| `WALK`, `SPRINT`, `CROUCH` | 7.6, 10.8, 3.2 m/s |
| `SLIDE`, `SLIDE_TIME` | 14.5 m/s, 0.7 s |
| `DASH`, `DASH_TIME` | 19 m/s, 0.16 s |
| `RUSH_TIME`, `RUSH_PACE` | 1.5 s, ×1.15 |
| `GROUND_ACCEL`, `AIR_ACCEL` | 90, 30 m/s² |
| `JUMP_SPEED`, `GRAVITY` | 7.4 m/s, 20 m/s² |
| `PAD_SPEED` (jump pad) | 13.4 m/s |
| `STEP_HEIGHT` | 0.45 m |
| `PITCH_LIMIT` | 1.54 rad |

### Actions and world

| Module | Values |
|---|---|
| `melee` | `CONE_COS` 0.55, `PUNISH` ×2; `RANGE` 2.4, `DAMAGE` 45, `COOLDOWN` 0.6 are unused (see `weapons/kit.rs`) |
| `grenade` | `FUSE` 1.4 s, `SPEED` 18, `LIFT` 4, `RADIUS` 6.5 m, `DAMAGE` 150; `COOLDOWN` 5 s is only the base the Quick Bandolier upgrade counts from |
| `blast` | `SELF_DAMAGE` 0.2, `PUSH` 13 |
| `barrel` | `HEALTH` 20, `RADIUS` 0.45, `HEIGHT` 1.2, `BLAST` 5 m, `DAMAGE` 110, `SHOVE` 15, `FUSE` 0.12 s |
| `water` | `WADE` 0.3 m, `SWIM` 1.3 m, `WADE_PACE` 0.72, `SWIM_PACE` 0.55, `SINK` 1.4, `STROKE` 3.6, `LEAP` 6.2 m/s |
| `slag` | `DPS` 16 |
| `heal` | `FODDER` 5, `DUELIST` 30, `ANCHOR` 40 |

### `director`

| Constant | Value |
|---|---|
| `SPAWN_INTERVAL` | 0.22 s |
| `WAVE_OVERLAP` (enemies left when the next wave comes) | 2 |
| `MAX_ALIVE` (awake at once) | 16 |
| `VENT_OFF`, `VENT_ON`, `VENT_DPS` | 6 s, 2.5 s, 6/s |
| `INTERACT_RANGE` | 2.8 m |

## Elsewhere

| What | Where |
|---|---|
| Weapon types, parts, named guns | `weapons/gun.rs` |
| Grades, stats, sights, stocks, part prices | `weapons/items.rs` |
| Primary and secondary fire | `weapons/fire.rs` |
| Damage bonuses and status effects | `weapons/resolve.rs` |
| Projectile speeds and blasts | `weapons/shots.rs` |
| Melee weapons and grenade kinds | `weapons/kit.rs` |
| Grenade effects | `burst.rs` |
| Powers, curses, modules, relics | `gear.rs` |
| Dash cooldown, grapple | `player.rs` |
| Species | `enemy/species.rs` |
| Attacks | `enemy/attacks.rs`, `enemy.rs` (`execute`) |
| Traits, limbs, strains, auras | `enemy/traits.rs`, `limbs.rs`, `support.rs` |
| Duelist band, Anchor patience, senses | `enemy.rs` |
| Rulers | `boss.rs` |
| Roster, room budgets, elite odds | `mission.rs` |
| Upgrades, rewards, shop | `campaign.rs` |
| War rules | `world.rs`, `turmoil.rs` |
| Terminal sector waves and threat | `director.rs` |
| Arena layouts | `arena.rs` |
| Slam damage | `shove.rs` |

## See also

[Combat](combat.md) · [Weapons](weapons.md) · [Gear](gear.md) ·
[Monsters](monsters/README.md) · [Sectors](sectors.md) ·
[Development](../engineering/development.md)
