# Tuning Reference

Where each gameplay number lives. Paths are under `crates/prodigon-sim/src/`.
After changing one, run the tests and the pacing report
(see [testing](../engineering/testing.md)) and update these docs.

## Simulation — `tuning.rs`

| Constant | Value |
| --- | --- |
| Tick rate | 60 Hz |
| Distance polling | every 5 ticks (12 Hz) |

## Player — `tuning.rs`, `player`

| Constant | Value |
| --- | --- |
| Health / plating | 100 / 25 |
| Regen delay / fill time | 3.5 s / 0.8 s |
| Radius, height, crouch height | 0.35, 1.8, 1.0 m |
| Walk / sprint / crouch | 7.6 / 10.8 / 3.2 m/s |
| Slide speed / duration | 14.5 m/s / 0.7 s |
| Ground / air acceleration | 90 / 30 m/s² |
| Jump speed / gravity | 7.4 m/s / 20 m/s² |
| Step height | 0.45 m |

## Actions — `tuning.rs`

| Group | Values |
| --- | --- |
| `melee` | range 2.4, cone cosine 0.55, damage 45, punish ×2, cooldown 0.6 s |
| `grenade` | cooldown 5 s, fuse 1.4 s, speed 18, lift 4, radius 6.5, damage 150 |
| `blast` | self damage 0.2, push 13 |
| `barrel` | health 20, radius 0.45, height 1.2, blast 5, damage 110, shove 15, fuse 0.12 s |
| `chain` | window 4 s, overdrive at 5, cooldown ×0.7 |
| `slag` | 16 damage per second |
| `heal` | Fodder 5, Duelist 30, Anchor 40 |

## Director — `tuning.rs`, `director`

| Constant | Value |
| --- | --- |
| Spawn interval | 0.22 s |
| Enemies left when the next wave comes | 2 |
| Most alive at once | 16 |
| Venting off / on | 6 s / 2.5 s |
| Venting damage | 6 per second |
| Interact range | 2.8 m |

## Outside `tuning.rs`

| What | Where |
| --- | --- |
| Weapon stats | `weapons.rs`, `Weapon::spec` |
| Enemy body and cooldown | `enemy.rs`, `Role::spec` |
| Attack timing and damage | `enemy.rs`, `Attack::spec` |
| Flinch and knockback | `enemy.rs`, `Enemy::react` |
| Gib limits | `enemy.rs`, `damage` |
| Duelist distance band, Anchor patience | `enemy.rs`, constants |
| Projectile speeds, lunge speeds, barrage layout | `enemy.rs`, `execute` |
| Wave composition, threat, wave count | `director.rs` |
| Score values | `lib.rs`, `Stats::score_kill` |
| Arena layouts, barrels, pools, spawn points | `arena.rs`, `Arena::for_sector` |

## See also

[Combat](combat.md) · [Weapons](weapons.md) · [Monsters](monsters.md) ·
[Sectors](sectors.md) · [Development](../engineering/development.md)
