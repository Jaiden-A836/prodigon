# Simulation events

`SimEvent` (`crates/prodigon-sim/src/events.rs`) is how the simulation tells the
presentation what happened. Events are one way: nothing sent back through them
changes the simulation. See [architecture](architecture.md).

## Consumers

| Short name | Where |
| --- | --- |
| audio | `audio.rs`, `from_events` ([sound effects](../presentation/sound-effects.md)) |
| fx | `render/fx.rs`, `react` ([effects](../presentation/effects.md)) |
| actors | `render/actors.rs`, `monster_events` ([models and animation](../presentation/models-and-animation.md)) |
| view | `render/viewmodel.rs`, `animate` |
| hud | `ui/hud.rs`, `feedback` ([interface and HUD](../presentation/ui-and-hud.md)) |
| flow | `flow.rs`, `watch_death` |

## Player

| Event | Payload | Sent when | Consumers |
| --- | --- | --- | --- |
| `PlatingHit` | none | Damage was taken by plating alone | audio, fx, hud |
| `HealthHit` | none | Damage reached health | audio, fx, hud |
| `PlatingRegenStarted` | none | Plating begins to refill | audio |
| `PlatingRegenComplete` | none | Plating is full again | audio, hud |
| `Hurt` | `from` | Damage from a known position | fx (camera kick toward it) |
| `Healed` | `amount`, `burst` | A kill restores health; `burst` marks a large one | audio, fx (burst only), hud (amount above zero) |
| `Jumped` | none | The player jumps | audio |
| `Landed` | `speed` | The player lands after falling faster than 6 m/s | audio, fx, view |
| `Slid` | none | A slide starts | audio |
| `PlayerDied` | none | Health runs out | audio, fx, flow |

## Weapons

| Event | Payload | Sent when | Consumers |
| --- | --- | --- | --- |
| `Shot` | `weapon`, `from`, `to`, `surface` | Once per pellet or beam; `surface` is the normal when it struck the level | audio, fx, view |
| `Melee` | `hit` | A gun-bash or Boiler shove | audio, fx, view |
| `GrenadeThrown` | none | A grenade leaves the hand | audio, view |
| `GrenadeBounced` | `pos` | A grenade bounces | audio, fx |
| `Explosion` | `pos` | A grenade or barrel blows up | audio, fx |
| `BarrelShoved` | `pos` | A barrel is shoved | audio, fx |
| `WeaponSwitched` | none | A different weapon is drawn | audio, view |

A shotgun blast sends one `Shot` per pellet. Audio drops identical sounds that
start in the same frame.

## Enemies

| Event | Payload | Sent when | Consumers |
| --- | --- | --- | --- |
| `EnemySpawned` | `entity`, `role`, `pos` | The director brings one in | audio, fx |
| `EnemyHit` | `entity`, `role`, `pos`, `dir`, `damage` | An enemy takes damage | audio, fx, actors |
| `EnemyKilled` | `entity`, `role`, `pos`, `dir`, `gib` | An enemy dies; `gib` means the body comes apart | audio, fx, actors |
| `EnemyWindup` | `entity`, `role`, `attack`, `pos` | An attack starts its telegraph | audio |
| `EnemyExecute` | `entity`, `role`, `attack`, `pos` | An attack lands or launches | audio, fx |

`actors` does not need the wind-up events: it poses each monster from the
`Enemy` component directly.

## Run and sector

| Event | Payload | Sent when | Consumers |
| --- | --- | --- | --- |
| `GateOpened` | `wave` | The next wave is released | audio |
| `SectorCleared` | none | No enemy is alive or waiting | audio |
| `SectorStarted` | `sector` | The terminal moves the run on | audio, fx, actors, hud |

## Missions

| Event | Payload | Sent when |
| --- | --- | --- |
| `Fired` | `frame` | A weapon fires |
| `Arc` | endpoints | Lightning jumps |
| `Hooked` | `from` | A tether catches the player |
| `Raised` | `pos` | A corpse gets up |
| `CorpseGibbed` | `pos`, `species` | A lying body is burst |
| `DoorMoved`, `DoorStopped` | `pos` | A door starts sliding, or comes to rest |
| `RoomSealed`, `RoomCleared` | none | A lockdown starts and ends |
| `ObjectiveStep`, `ObjectiveComplete` | none | The objective moves on |
| `Extracted` | none | The player leaves by the exit gate |
| `GateEntered` | none | The player steps into the open slipgate at home |
| `Said` | `who`, `line` | Someone at home speaks |
| `Arrived` | none | The newcomer has held the gate |
| `KeyTaken` | none | The key to the locked way is picked up | audio, UI |
| `IronFound` | `amount` | A cache or locker is broken open |
| `StageCleared` | | A step of a situation is finished |
| `Surprised` | `kind` | The area's surprise happens |
| `PartLost` | `entity`, `species`, `part`, `pos`, `dir` | A part is shot off a monster |
| `Slammed` | `pos` | A flung monster hits a wall or another |
| `SideDone` | `kind` | An optional job is finished |
| `Recalled` | | The suit pulls the player back from death |
| `PropWorked` | `kind`, `pos` | A prop goes off or is used |
| `StationUsed` | station | A base station is opened |

## Adding an event

Add the variant in `events.rs`, write it from a system with
`MessageWriter<SimEvent>`, then handle it in each consumer that needs it.
`audio::from_events` matches every variant, so the compiler points there first.
