# Testing

What is checked automatically, and what is not. See
[development](development.md).

## Running

```bash
cargo test
cargo clippy --all-targets -- -D warnings
```

There are 112 tests: 95 in the simulation and 17 in the app. One of them,
`pacing_report`, is ignored unless asked for.

## Simulation tests

Paths are under `crates/prodigon-sim/src/`.

### `tests.rs` (37): the whole schedule, headless

| Area | Tests |
| --- | --- |
| Determinism and restarts | `the_same_seed_replays_the_same_run`, `an_idle_player_dies_and_the_run_restarts_clean`, `events_report_damage` |
| Attacks and damage | `sliding_into_fodder_interrupts_its_lunge`, `every_role_keeps_the_three_phase_cycle`, `every_species_winds_up_before_it_acts`, `closed_gates_keep_enemies_idle`, `a_lunge_hits_plating_first`, `a_bash_kill_heals_health`, `a_ward_needs_a_bash`, `every_attack_of_a_ruler_lands` |
| Monsters | `a_shot_corpse_is_blown_apart`, `a_monster_hit_by_another_turns_on_it`, `a_gnasher_comes_apart_where_it_is_hit`, `an_upright_monster_comes_apart_where_it_is_hit`, `a_monster_flung_into_a_wall_is_hurt`, `a_monster_knocked_onto_spikes_stays_there`, `a_parasite_takes_a_host_and_changes_it`, `a_skullcap_stands_its_host_up_once`, `those_who_hang_back_help_the_others` |
| Base and arrival | `the_base_is_safe_and_only_the_range_allows_shooting`, `an_open_slipgate_takes_whoever_steps_into_it`, `a_newcomer_wakes_holds_the_gate_and_is_taken_in`, `survivors_brought_home_live_in_the_quarter_on_clear_floor`, `base_furniture_is_solid_and_stations_stay_usable`, `blind_walking_never_gets_inside_the_base` |
| Missions | `a_boss_mission_ends_when_the_boss_falls`, `a_level_is_peopled_from_the_start_and_sleepers_wake_when_hurt`, `optional_work_is_set_out_and_done_by_hand`, `a_quit_area_resumes_at_its_checkpoint`, `a_cache_is_taken_by_walking_over_it`, `a_siege_is_won_when_the_last_wave_falls`, `blind_walking_never_gets_inside_a_mission` |
| Movement and gear | `a_lift_carries_the_player_up_and_a_pad_throws_them`, `the_suit_recalls_the_player_once`, `a_dash_and_a_relic_do_their_work`, `stairs_are_climbed_and_pools_are_left` |

### Module tests

| File | Tests |
| --- | --- |
| `weapons/tests.rs` (11) | `every_type_hurts_with_either_trigger`, `rolled_guns_are_legal_and_stay_in_one_band`, `every_rolled_part_fires`, `a_gun_survives_being_saved`, `grade_buys_options_more_than_power`, `guns_saved_with_the_old_grades_still_load`, `a_lens_and_a_stock_change_how_it_fires`, `no_two_types_are_the_same_gun`, `every_grenade_goes_off`, `a_third_blow_finishes`, `every_unique_is_legal_and_twenty_are_mythical` |
| `campaign/tests.rs` (13) | `every_region_has_a_mission_and_the_first_weapons_are_won`, `two_rulers_broken_move_the_war_to_the_next_front`, `every_type_is_unlocked_in_time_and_offers_stay_fresh`, `death_takes_what_was_carried_and_nothing_else`, `a_save_reads_back_and_survives_what_it_does_not_know`, `parts_move_between_the_shelf_and_the_gun`, `the_armorer_sells_each_part_once_and_raises_grades`, `grenades_and_blades_are_earned_or_bought`, `a_death_leaves_a_nemesis_to_win_the_gun_back_from`, `events_are_answered_and_recruits_and_wagers_are_paid_for`, `modules_are_bought_once_and_two_are_worn`, `the_daily_war_is_the_same_for_a_day_and_keeps_the_best_time`, `the_heart_ends_the_story_and_the_war_runs_on` |
| `arena/layout.rs` (8) | `levels_are_sound`, `keys_come_before_locks`, `levels_climb`, `seeds_decide_the_level`, `every_room_can_be_walked_to`, `five_hundred_seeds_give_open_looping_levels`, `levels_have_stairs_water_and_high_ground`, `halls_have_walkways_to_pass_under_and_closets_to_spring` |
| `arena.rs` (3) | `spawn_points_are_clear_of_blocks`, `arenas_keep_their_size`, `a_shut_door_blocks_sight` |
| `vitals.rs` (3) | `plating_absorbs_before_health`, `any_hit_resets_the_regen_delay`, `heals_never_refill_plating` |
| `story.rs` (3) | `everyone_always_has_something_to_say`, `news_is_told_before_old_talk`, `the_radio_has_a_line_for_every_step_of_every_front` |
| `world.rs` (2) | `fronts_are_stable_distinct_and_every_tree_can_be_finished`, `every_mutator_cuts_both_ways` |
| `turmoil.rs` (2) | `events_come_and_go`, `events_and_wagers_change_the_mission` |
| `arena/tiles.rs` | `equal_tiles_merge` |
| `boss.rs` | `two_hundred_rulers_in_a_row_never_repeat` |
| `gear.rs` | `modules_all_do_something` |
| `mission.rs` | `a_level_is_neither_empty_nor_crowded` |
| `nav.rs` | `routes_climb_stairs_only` |
| `physics.rs` | `a_shoved_body_stays_in_the_arena` |
| `seed.rs` | `streams_repeat_and_stay_apart` |
| `situation.rs` | `every_region_has_situations_that_can_be_played_in_order` |
| `playtest.rs` (5) | See below |

## App tests

Paths are under `crates/prodigon/src/`.

| File | Tests |
| --- | --- |
| `flow.rs` | `intro_plays_only_on_a_new_game`, `settings_returns_to_its_origin`, `menus_cannot_skip_states` |
| `saves.rs` | `slots_are_made_copied_renamed_and_deleted`, `a_slot_reads_back_what_was_written`, `old_progress_becomes_the_first_slot`, `dates_follow_the_calendar` |
| `controls.rs` | `rebinding_swaps_instead_of_duplicating` |
| `audio/music.rs` | `the_score_follows_the_danger`, `the_calm_score_leaves_silence`, `every_theme_plays_and_breathes`, `a_new_run_starts_quiet` |
| `audio/synth.rs` | `every_effect_is_audible_and_within_range` |
| `render/monsters.rs` | `models_match_their_hitboxes` |
| `render/geometry.rs` | `face_windings_point_outward` |
| `ui/logo.rs` | `drawings_are_rectangular` |
| `ui/captions.rs` | `long_lines_wrap_without_losing_words` |

The save tests write under `target/test-saves`.

## The playtest bot

`playtest.rs` plays the simulation through its ordinary input.

| Test | Checks |
| --- | --- |
| `a_bot_can_clear_every_arena` | Seeds 1 to 3, unable to die, reach sector 5 with no lull of 45 s or more |
| `a_bot_can_finish_missions` | Every objective on 10 seeds can be finished and left |
| `a_bot_can_finish_every_situation` | All three steps of every situation |
| `a_bot_can_bring_down_rulers` | Rulers covering every trick and body can be killed |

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

Compare reports before and after a balance change; the bot is not a measure of
player difficulty. See [tuning](../game/tuning.md).

## Not covered

| Area | How to check |
| --- | --- |
| Input, feel and frame rate in a real window | `cargo run --release` and play |
| How sounds and music sound | Listen, or use [`--render-audio`](command-line.md#audio-files) |
| Whether screens look right | [`--capture`](command-line.md#screenshots) and look |
| Window mode and resolution changes | Change them in game |

## Adding a test

Whole-game behaviour goes in `crates/prodigon-sim/src/tests.rs`, which has
helpers to place one enemy (`spawn`), release it (`open_gate`) and step ticks
(`step`).
