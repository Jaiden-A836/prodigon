# We need to plan out and design this game

<!-- Rendered from task.json. Change it with `dotfiles ai task`, not by editing this file. -->

Status: active · started 2026-12-26 14:02 · updated 2026-12-26 22:45

## Goal

We need to plan out and design this game so that it's much more fun and has an endless amount of content

My takes/ideas:

1. issues: very reptitive, inly 3 weapons, progress is kinda boring, not many enemies, objects are tliterally the exact same
2. Ideas: we can modularize weapons and enemeis and obejctives and the levels, we can make it mroe detemrinistic so that it's never the exact same. for wepaons, at the start of the game it should start off the player with a pistol.. as said in the designs, the player gains more weapons via coempting objectives. for maps/levels, you should make it an acutal bigger map, not jsut a one-off sized map. It's kinda like this: you start off in a base (yes a base you can walk around in, kidna home base of hwere you can stratgize, swap out wwepaons, hold wepaoons, train maybe, etc), you can pck objectives and such at a base table or screen thingy. you kidna ge tit? we're going to coemptley overhaul quite a bit of teh game


good news:
the game is going vevry very well, the art is *perfect*, VFX works, it looks perfect, gameplay/combat isnt *terible* it's acutally pretty good. the only probelm is that tehre isnt enough varatinon nor content, otehr than that it's good

so your going to plan this out, I then will switch to a smaller model right after you plan it (if I appraove it) then we will get to work.

And yes, you can go based off of otehr video games:
I storngly suggest you look up thigns about game design and from other video games like Quake 1(by which I took anaitmions and VFx and such from Quake 1). here's the thign about Quake 1, you cant get 100% content from it since it has a different ish gampley kidna ish of how you progress thoruhg levels; but since we are basing a lot off of it, you can get all visuals from it, sounds from it, weapon ideas (for our game, I want you to ensure it has and endless amount of weapons, and they can be crazy to cool to wierd... kida similar to DOOM in a way of that DOOM has ridoulcs wepaons, but our game will have meanignful weapons that make sense. you can look at diesngs to underrsntad some stuff)

## Steps

1. [x] Level foundation: seeds, tile maps, templates, grid, height-aware nav and physics, doors; 3 arenas converted
2. [x] Generated missions: layout generator, 12 Foundry rooms, encounters, per-room rendering, Relight and Purge, extraction
3. [x] Base and campaign: walkable base, mission table, armory, saving, death rule, Stub pistol, 4 slots; user playtest
4. [x] Weapon system: parts, twists, generic firing, first 8 types, rewards, workbench, quartermaster
5. [x] Enemies: species data, 8 new monsters, elite traits; user playtest
6. [x] Places: props, 3 more regions, 36 rooms, remaining objectives, mutators, contracts
7. [x] Remaining weapons, named weapons, bosses, the Pit, trophy hall, upgrades, music; user playtest
8. [ ] Tuning: pacing, balance, performance, docs

## Handoff

- Done: 7 of 8 steps.
- Next: step 8, Tuning: pacing, balance, performance, docs
- Files touched: `crates/prodigon/src/ui/stations.rs`, `crates/prodigon/src/render/props.rs`

## Log

- 2026-12-26 14:11 prompt: I've switched, start
- 2026-12-26 14:27 prompt: <task-notification> <task-id>bl2of2nrj</task-id> <tool-use-id>toolu_01Nrr42XpMJHqZVGr7TXVReb</tool-use-id> <output-file>/private/tmp/claude-
- 2026-12-26 14:31 prompt: Build missions
- 2026-12-26 14:32 prompt: NOTE: eplase cotlme all tasks fulyl autnmously, dont stop until your 100% done or if you have a serious diesgn question.
- 2026-12-26 16:12 edited 2: crates/prodigon/src/ui/stations.rs, crates/prodigon/src/render/props.rs
- 2026-12-26 16:33 prompt: This is great great progress, some thigns I want you to fix before we move on (and yes, i just played it): there's some issues with the base
- 2026-12-26 16:52 prompt: <task-notification> <task-id>bztzgvpi8</task-id> <tool-use-id>toolu_01Rnzgq5aVkNAFdqjkWn31Gw</tool-use-id> <output-file>/private/tmp/claude-
- 2026-12-26 17:06 prompt: <task-notification> <task-id>bcqbpot37</task-id> <tool-use-id>toolu_01N2tcBYf7gCs41M2YHuE8xX</tool-use-id> <output-file>/private/tmp/claude-
- 2026-12-26 17:06 prompt: <task-notification> <task-id>bdvfh3p02</task-id> <tool-use-id>toolu_01A9mpdyRTp8wYDG7DFTZrzs</tool-use-id> <output-file>/private/tmp/claude-
- 2026-12-26 17:35 prompt: <task-notification> <task-id>bvggdznwu</task-id> <tool-use-id>toolu_01Xz4uaQJjedANcNEg75ntHJ</tool-use-id> <output-file>/private/tmp/claude-
- 2026-12-26 18:07 prompt: <task-notification> <task-id>bn47pzcao</task-id> <tool-use-id>toolu_01Rhdxg8LSpEzqNWpDM7q6P3</tool-use-id> <output-file>/private/tmp/claude-
- 2026-12-26 18:30 prompt: <task-notification> <task-id>b7yvi5z9i</task-id> <tool-use-id>toolu_01Kw3W31yCvTQs6uH7mZwAVK</tool-use-id> <output-file>/private/tmp/claude-
- 2026-12-26 18:33 prompt: <task-notification> <task-id>bsd94qrwj</task-id> <tool-use-id>toolu_01RH254yKwWyVHsA4vfn9hT6</tool-use-id> <output-file>/private/tmp/claude-
- 2026-12-26 18:39 prompt: <task-notification> <task-id>bpe2ow4ea</task-id> <tool-use-id>toolu_01CH1EyCUpNY1wZqnMiKh1XA</tool-use-id> <output-file>/private/tmp/claude-
- 2026-12-26 18:47 prompt: <task-notification> <task-id>bjuq81ydi</task-id> <tool-use-id>toolu_01Pvb7MfqA87gFJGFsk6jZki</tool-use-id> <output-file>/private/tmp/claude-
- 2026-12-26 19:50 prompt: commit/push all changes
- 2026-12-26 20:10 prompt: ok so now I want you to do this next: I want you to grealty upgrade the UI in the mission table: it should be more of a more of a cooler loo
- 2026-12-26 22:35 prompt: commit/push on current branch please
- 2026-12-26 22:45 prompt: OK PERFECT! HEre's what to do: 1. on the current model, you will make a high end plan, we will design together on how to make sthis game eve
