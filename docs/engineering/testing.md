# Testing

What is checked automatically, and what is not. See
[development](development.md).

## Running

```bash
cargo test
```

```bash
cargo clippy --all-targets -- -D warnings
```

There are 31 tests and one ignored report. The newest cover tile maps, doors,
routing over stairs and the seeded random streams.

## Simulation tests

These run the real schedule with no window.

| Test | File | Checks |
| --- | --- | --- |
| `sliding_into_fodder_interrupts_its_lunge` | `tests.rs` | A slide breaks a Fodder attack |
| `every_role_keeps_the_three_phase_cycle` | `tests.rs` | No role skips or reorders an attack phase |
| `closed_gates_keep_enemies_idle` | `tests.rs` | Enemies behind closed gates do not engage |
| `a_lunge_hits_plating_first` | `tests.rs` | Plating absorbs damage before health |
| `a_bash_kill_heals_health` | `tests.rs` | A gun-bash kill restores health |
| `an_idle_player_dies_and_the_run_restarts_clean` | `tests.rs` | A restart carries nothing over |
| `the_same_seed_replays_the_same_run` | `tests.rs` | Determinism |
| `events_report_damage` | `tests.rs` | Damage sends events |
| `plating_absorbs_before_health` | `vitals.rs` | Damage split |
| `any_hit_resets_the_regen_delay` | `vitals.rs` | Even a tiny hit restarts the delay |
| `heals_never_refill_plating` | `vitals.rs` | Healing affects health only |
| `spawn_points_are_clear_of_blocks` | `arena.rs` | No layout spawns inside geometry |
| `arenas_keep_their_size` | `arena.rs` | Every arena floor is 40 m square |
| `a_shut_door_blocks_sight` | `arena.rs` | A door stops rays only while shut |
| `equal_tiles_merge` | `arena/tiles.rs` | Equal tiles join into one block |
| `routes_climb_stairs_only` | `nav.rs` | Routes use stairs, not high ledges |
| `streams_repeat_and_stay_apart` | `seed.rs` | Seeded streams repeat and differ by label |
| `a_bot_can_clear_every_arena` | `playtest.rs` | See below |

## App tests

| Test | File | Checks |
| --- | --- | --- |
| `intro_plays_only_on_a_new_game` | `flow.rs` | Intro and retry routing |
| `settings_returns_to_its_origin` | `flow.rs` | Back from Settings |
| `menus_cannot_skip_states` | `flow.rs` | Invalid requests are refused |
| `rebinding_swaps_instead_of_duplicating` | `controls.rs` | No input is bound twice |
| `models_match_their_hitboxes` | `render/monsters.rs` | Polygon count and height of each monster |
| `face_windings_point_outward` | `render/geometry.rs` | Mesh faces point out |
| `drawings_are_rectangular` | `ui/logo.rs` | The logo pixel drawings are well formed |
| `every_effect_is_audible_and_within_range` | `audio/synth.rs` | No silent, broken or clipping effect |
| `the_score_follows_the_danger` | `audio/music.rs` | Music rises at once and falls gradually |
| `the_calm_score_leaves_silence` | `audio/music.rs` | The quiet score is not a drone |

## The playtest bot

`crates/prodigon-sim/src/playtest.rs` plays the simulation through its ordinary
input. It aims at the nearest visible enemy, fires the Riveter or Boiler by
range, bashes, throws grenades, routes toward enemies it cannot see and uses the
terminal when a sector is clear. It switches to the Lance for targets farther than 16 m.

`a_bot_can_clear_every_arena` runs seeds 1 to 3 with the bot immortal. Each must
reach sector 5 without going 45 seconds with no kill while a fight is on, which
catches unreachable or stuck enemies.

### Pacing report

```bash
cargo test -p prodigon-sim pacing_report -- --ignored --nocapture
```

Seeds 1 to 8 with a mortal bot, up to sector 12 or 12 minutes of game time.

| Field | Meaning |
| --- | --- |
| `sector` | Highest sector reached |
| `seconds` | Game time played |
| `kills` | Enemies killed |
| `died` | Whether the bot died |
| `longest_lull` | Longest stretch without a kill, in seconds |
| `hurt` | Hits that reached health |

The bot aims perfectly and never dodges on purpose, so compare reports before
and after a balance change rather than reading them as player difficulty. See
[tuning](../game/tuning.md).

## Not covered

No automated test covers these; check them by hand.

| Area | How to check |
| --- | --- |
| Input, feel and frame rate in a real window | `cargo run --release` and play |
| How the sounds and music actually sound | Listen, or render with `--render-audio` and play the files |
| Whether screens look right | Render with `--capture` and look at the images |
| Settings changes to window mode and resolution | Change them in game |

## Adding a test

Simulation behavior goes in `crates/prodigon-sim/src/tests.rs`, which has
helpers to place one enemy (`spawn`), release it (`open_gate`) and step ticks
(`step`).
