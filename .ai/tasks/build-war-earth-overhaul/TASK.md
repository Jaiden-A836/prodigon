# Build the war for Earth overhaul

<!-- Rendered from task.json. Change it with `dotfiles ai task`, not by editing this file. -->

Status: done · started 2026-12-26 23:41 · updated 2026-12-27 12:11

## Steps

1. [x] Quick fixes: lamp fixtures, base music, menu trim
2. [x] Unlimited saves and main menu; old progress becomes the first save
3. [x] New Bastion and slipgate travel
4. [x] Vanguards, playable intro, story beats table
5. [x] Monsters placed at load, waking, closets, infighting
6. [x] Open areas: new generator, bridges, lifts, air routing, first set pieces
7. [x] Situations, side objectives, survivors, relays, recall, Black Iron, living-machine scenery
8. [x] Body parts, shoving, traps, weapon and kill feel on existing content (Gnasher first, user tries it)
9. [x] Items: rarity, stats, six part slots, bench
10. [x] New weapons, melee and grenades
11. [x] Monsters: strains, flyers, passives, parasites, reactions
12. [x] World map: fronts, regions, names, global mutators
13. [x] Modular bosses
14. [x] World events, sieges, recruits, nemesis, wagers
15. [x] Six new Places
16. [x] Uniques, modules, relics, cursed gear, movement kit, daily war
17. [x] Story fronts, Heart, endless play
18. [x] Tuning, speed and docs

## Decisions

- 2026-12-26 23:41 Approved design and build rules: /Users/jaidenallen/.claude/plans/we-need-to-plan-nifty-noodle.md. Read the matching section before each step. User plays after steps 2, 4, 7, 11 and 18, and approves Gnasher body parts in step 8 before other monsters. No code written yet.

## Handoff

- Done: 18 of 18 steps.
- Files touched: `crates/prodigon/src/saves.rs`, `crates/prodigon/src/ui/saves.rs`, `crates/prodigon-sim/src/story.rs`, `crates/prodigon-sim/src/garrison.rs`, `crates/prodigon/src/ui/captions.rs`, `crates/prodigon-sim/src/situation.rs`, `crates/prodigon-sim/src/side.rs`, `crates/prodigon/src/render/world/scenery.rs`, `crates/prodigon/src/render/vanguards.rs`, `crates/prodigon-sim/src/world.rs`, `crates/prodigon-sim/src/boss.rs`, `crates/prodigon-sim/src/turmoil.rs`, `crates/prodigon-sim/src/gear.rs`

## Log

- 2026-12-27 03:10 prompt: <task-notification> <task-id>bq3mxbkul</task-id> <tool-use-id>toolu_01ThHxC8sLYn33c5mAQpnKmF</tool-use-id> <output-file>/private/tmp/claude-
- 2026-12-27 03:19 prompt: <task-notification> <task-id>bc8kl51kt</task-id> <tool-use-id>toolu_01HiJah6e6A64ac2fh9beztk</tool-use-id> <output-file>/private/tmp/claude-
- 2026-12-27 03:40 edited 1: crates/prodigon/src/render/world/scenery.rs
- 2026-12-27 03:49 prompt: <task-notification> <task-id>baftu112u</task-id> <tool-use-id>toolu_01JPLedoPqZUtVLT58z1FZsN</tool-use-id> <output-file>/private/tmp/claude-
- 2026-12-27 03:58 prompt: <task-notification> <task-id>bnd0jyr60</task-id> <tool-use-id>toolu_01BLst9oByACz3C2n6ooN4th</tool-use-id> <output-file>/private/tmp/claude-
- 2026-12-27 04:19 prompt: <task-notification> <task-id>b69zwp569</task-id> <tool-use-id>toolu_017BeXBwL98f31zpjgwEhQgM</tool-use-id> <output-file>/private/tmp/claude-
- 2026-12-27 04:36 prompt: <task-notification> <task-id>b8jxgkoch</task-id> <tool-use-id>toolu_017LK3GngTBEiqGSsdFd9xSp</tool-use-id> <output-file>/private/tmp/claude-
- 2026-12-27 04:46 prompt: <task-notification> <task-id>b2bipkjby</task-id> <tool-use-id>toolu_018t8dRFkULxWkvqVfks15Xf</tool-use-id> <output-file>/private/tmp/claude-
- 2026-12-27 04:59 prompt: <task-notification> <task-id>brp47nejz</task-id> <tool-use-id>toolu_012Xir5P2aGxn7Q7rS1AVfsY</tool-use-id> <output-file>/private/tmp/claude-
- 2026-12-27 05:10 prompt: <task-notification> <task-id>bxahjxyme</task-id> <tool-use-id>toolu_01RDa7DXhtw2paWVA78DRJuD</tool-use-id> <output-file>/private/tmp/claude-
- 2026-12-27 05:22 prompt: some notes: I coudlnt test it because the base, collisions, itneaciton, and may thigns do not work proepl.. you ust acutally test eeveyrhtin
- 2026-12-27 05:38 prompt: <task-notification> <task-id>bik26vw2v</task-id> <tool-use-id>toolu_018GZnDAu8X7d6TW6VB2rqX5</tool-use-id> <output-file>/private/tmp/claude-
- 2026-12-27 06:12 prompt: <task-notification> <task-id>bhcvgf5o2</task-id> <tool-use-id>toolu_01RgTDpQE3r6iZN8VLuxKsU1</tool-use-id> <output-file>/private/tmp/claude-
- 2026-12-27 06:22 edited 1: crates/prodigon/src/render/vanguards.rs
- 2026-12-27 06:33 prompt: <task-notification> <task-id>bajue3el3</task-id> <tool-use-id>toolu_01TwWyjKazkQVJGxCcsJ3Dcz</tool-use-id> <output-file>/private/tmp/claude-
- 2026-12-27 07:10 prompt: <task-notification> <task-id>bgflclzk9</task-id> <tool-use-id>toolu_0183b6KUFfqcQEYL6nGQVdCL</tool-use-id> <output-file>/private/tmp/claude-
- 2026-12-27 07:21 prompt: <task-notification> <task-id>bqwbf1sep</task-id> <tool-use-id>toolu_01NJoKLGSH9txRRGWp9kWwDB</tool-use-id> <output-file>/private/tmp/claude-
- 2026-12-27 07:41 prompt: <task-notification> <task-id>bplm7lntr</task-id> <tool-use-id>toolu_01SqqXM8Pa2pnamHzgSjXM95</tool-use-id> <output-file>/private/tmp/claude-
- 2026-12-27 07:57 prompt: <task-notification> <task-id>brof04d9a</task-id> <tool-use-id>toolu_017fPo116xLUsBz62jFNMySL</tool-use-id> <output-file>/private/tmp/claude-
- 2026-12-27 08:20 prompt: <task-notification> <task-id>bgpz31qfi</task-id> <tool-use-id>toolu_01PFxRejpSjymN8rU8t95nCf</tool-use-id> <output-file>/private/tmp/claude-
- 2026-12-27 08:24 prompt: <task-notification> <task-id>bcrvqlv33</task-id> <tool-use-id>toolu_016vd7Z6hkMBPi5W9FMrnccn</tool-use-id> <output-file>/private/tmp/claude-
- 2026-12-27 08:27 prompt: <task-notification> <task-id>bz92sebmn</task-id> <tool-use-id>toolu_01SQnLZHki962484BHLsC5Ps</tool-use-id> <output-file>/private/tmp/claude-
- 2026-12-27 08:36 prompt: <task-notification> <task-id>beokwsml9</task-id> <tool-use-id>toolu_01RJdzf1xCWdWmvY67rUcrpJ</tool-use-id> <output-file>/private/tmp/claude-
- 2026-12-27 09:02 prompt: <task-notification> <task-id>bfd0a9ou6</task-id> <tool-use-id>toolu_01MbdeuyHNhQ4jjM2pjQB3T8</tool-use-id> <output-file>/private/tmp/claude-
- 2026-12-27 09:24 prompt: <task-notification> <task-id>b4e017jzr</task-id> <tool-use-id>toolu_01LiFarSLNmyqFnvKCWLGQQE</tool-use-id> <output-file>/private/tmp/claude-
- 2026-12-27 09:40 edited 2: crates/prodigon-sim/src/world.rs, crates/prodigon-sim/src/boss.rs
- 2026-12-27 09:45 prompt: <task-notification> <task-id>bcp3tgib4</task-id> <tool-use-id>toolu_012aYeqWcM8Ny8u9fKS6Bg4u</tool-use-id> <output-file>/private/tmp/claude-
- 2026-12-27 09:58 edited 1: crates/prodigon-sim/src/turmoil.rs
- 2026-12-27 10:05 prompt: <task-notification> <task-id>b6c0yn6mw</task-id> <tool-use-id>toolu_0126kxfXUNceSbSyWWw6hRmq</tool-use-id> <output-file>/private/tmp/claude-
- 2026-12-27 10:26 prompt: <task-notification> <task-id>bfz1cr8mq</task-id> <tool-use-id>toolu_012D2io3roBzGKPf8RC7m5Vx</tool-use-id> <output-file>/private/tmp/claude-
- 2026-12-27 10:36 edited 1: crates/prodigon-sim/src/gear.rs
- 2026-12-27 10:44 prompt: <task-notification> <task-id>blq7jqh69</task-id> <tool-use-id>toolu_01ToqQStYusMRMG7iRUVwFWV</tool-use-id> <output-file>/private/tmp/claude-
- 2026-12-27 11:36 prompt: <task-notification> <task-id>b01rdw53a</task-id> <tool-use-id>toolu_01UfrsGGkwEsMzYExdTzdXgk</tool-use-id> <output-file>/private/tmp/claude-
- 2026-12-27 11:43 prompt: <task-notification> <task-id>b1f3xfafk</task-id> <tool-use-id>toolu_011G1xxPs8zxzKFYrXVWZb3b</tool-use-id> <output-file>/private/tmp/claude-
- 2026-12-27 11:48 prompt: <task-notification> <task-id>bx5ncsjft</task-id> <tool-use-id>toolu_016d8cBsbpbd383v49m2r9yz</tool-use-id> <output-file>/private/tmp/claude-
- 2026-12-27 11:50 prompt: <task-notification> <task-id>bsgecrou8</task-id> <tool-use-id>toolu_01CV44TxooPXMBPfrwwxwL9D</tool-use-id> <output-file>/private/tmp/claude-
- 2026-12-27 11:52 prompt: <task-notification> <task-id>b1u5iul4d</task-id> <tool-use-id>toolu_01TX9oLb5ZEk2dXh9D3X9q9f</tool-use-id> <output-file>/private/tmp/claude-
- 2026-12-27 11:55 prompt: <task-notification> <task-id>b8zqgeqg7</task-id> <tool-use-id>toolu_012w2JAhzgRk3WW1vB5MWzbt</tool-use-id> <output-file>/private/tmp/claude-
- 2026-12-27 11:58 prompt: <task-notification> <task-id>b730z8rw5</task-id> <tool-use-id>toolu_013tRHPAdQgd66CTbvE8GF6K</tool-use-id> <output-file>/private/tmp/claude-
- 2026-12-27 12:11 prompt: <task-notification> <task-id>bio70l4sw</task-id> <tool-use-id>toolu_01QZ9DH6DZQ7bRwuAaRQd1ah</tool-use-id> <output-file>/private/tmp/claude-
