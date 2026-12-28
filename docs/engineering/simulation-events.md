# Simulation events

`SimEvent` (`crates/prodigon-sim/src/events.rs`) is how the simulation says what
happened. The presentation never answers through them. Some simulation systems
read them too, for example contracts and side jobs. See
[architecture](architecture.md).

## Consumers

| Short name | Where |
| --- | --- |
| audio | `audio.rs` ([sound effects](../presentation/sound-effects.md)) |
| fx | `render/fx.rs` ([effects](../presentation/effects.md)) |
| actors | `render/actors.rs` ([models and animation](../presentation/models-and-animation.md)) |
| arms | `render/arms.rs` |
| view | `render/viewmodel.rs` |
| hud | `ui/hud.rs` ([interface and HUD](../presentation/ui-and-hud.md)) |
| objectives | `ui/mission.rs` |
| captions | `ui/captions.rs` |
| flow | `flow.rs` |
| campaign | `campaign.rs` in the app |

## Player

| Event | Payload | Meaning | Consumers |
| --- | --- | --- | --- |
| `PlatingHit` | | Damage taken by plating alone | audio, fx, hud |
| `HealthHit` | | Damage reached health | audio, fx, hud |
| `PlatingRegenStarted` | | Plating begins to refill | audio |
| `PlatingRegenComplete` | | Plating is full again | audio, hud |
| `Hurt` | `from` | Where damage came from | audio, fx |
| `Healed` | `amount`, `burst` | Health restored; `burst` marks a large one | audio, fx, hud |
| `Recalled` | | The suit pulled the player back from death | audio, objectives |
| `PlayerDied` | | Health ran out | audio, fx |
| `Jumped` | | Jump, air jump or grapple attach | audio |
| `Landed` | `speed` | Landed out of water, falling faster than 6 m/s | audio, fx, view |
| `Slid` | | A slide or dash starts | audio |
| `Splash` | `pos` | Fell into water | audio, fx |
| `Hooked` | `from` | A line caught the player | audio |
| `PadThrew` | `pos` | A jump pad threw the player | audio |

## Weapons and blasts

| Event | Payload | Meaning | Consumers |
| --- | --- | --- | --- |
| `Fired` | `frame` | A weapon discharged, once per discharge | audio, view |
| `Shot` | `frame`, `from`, `to`, `surface` | One pellet or beam; `surface` is the normal if it struck the level | audio, fx |
| `Arc` | `from`, `to` | Lightning between two points | audio, arms |
| `Melee` | `hit` | A melee swing | audio, fx, view |
| `WeaponSwitched` | | Another weapon drawn | audio, view |
| `GrenadeThrown` | | A grenade left the hand | audio, view |
| `GrenadeBounced` | `pos` | A grenade bounced | audio, fx |
| `Burst` | `kind`, `pos` | A grenade other than a plain blast went off | audio, fx |
| `Explosion` | `pos` | A blast | audio, fx |
| `BarrelShoved` | `pos` | A barrel was shoved | audio, fx |

## Monsters

| Event | Payload | Meaning | Consumers |
| --- | --- | --- | --- |
| `EnemySpawned` | `entity`, `species`, `pos` | A monster arrives | audio, fx |
| `EnemyHit` | `entity`, `species`, `pos`, `dir`, `damage` | A monster takes damage | audio, fx, actors |
| `EnemyKilled` | `entity`, `species`, `pos`, `dir`, `gib` | A monster dies; `gib` means it comes apart | audio, fx, actors, campaign |
| `EnemyWindup` | `entity`, `species`, `attack`, `pos` | An attack starts its telegraph | audio |
| `EnemyExecute` | `entity`, `species`, `attack`, `pos` | An attack lands or launches | audio, fx |
| `Ridden` | `entity`, `rider`, `pos` | A parasite takes hold | audio, fx |
| `Reaction` | `pos`, `name` | Two effects meet in a monster, or another named moment | audio, fx |
| `Raised` | `pos` | A corpse gets up | audio, objectives |
| `PartLost` | `entity`, `species`, `part`, `pos`, `dir` | A part is shot off | audio, fx, actors |
| `CorpseGibbed` | `pos`, `species` | A lying body is blown apart | audio, fx, actors |
| `Slammed` | `pos` | A flung monster hits a wall or another | audio, fx |

## Run, mission and base

| Event | Payload | Meaning | Consumers |
| --- | --- | --- | --- |
| `GateOpened` | `wave` | The next wave comes in | audio |
| `SectorStarted` | `sector` | The run moves to a new sector | audio, fx, actors, hud |
| `SectorCleared` | | No enemy left in the sector | audio |
| `RoomSealed`, `RoomCleared` | | A room locks down and is cleared | audio, objectives |
| `ObjectiveStep`, `ObjectiveComplete` | | The objective moves on | audio, objectives |
| `StageCleared` | | A step of a situation is done | audio, objectives, campaign |
| `SideDone` | `kind` | An optional job is done | audio, objectives |
| `Surprised` | `kind` | The area's surprise happens | audio, objectives |
| `KeyTaken` | | The key to a locked way was picked up | audio, objectives |
| `IronFound` | `amount` | Black Iron found | audio, objectives |
| `Extracted` | | The player left the area | audio, fx, actors, flow |
| `GateEntered` | | The player stepped into the slipgate at home | audio, flow |
| `DoorMoved`, `DoorStopped` | `pos` | A door starts moving or comes to rest | audio |
| `PropWorked` | `kind`, `pos` | A prop did what it does | audio |
| `StationUsed` | station | A base station was used | audio, flow |
| `Said` | `who`, `line` | Someone at home speaks | audio, captions |
| `Arrived` | | The newcomer joined the garrison | audio, flow |

## Adding an event

Add the variant in `events.rs`, write it from a system with
`MessageWriter<SimEvent>`, then handle it in each consumer that needs it.
