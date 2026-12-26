# We need to plan out and design this game

<!-- Rendered from task.json. Change it with `dotfiles ai task`, not by editing this file. -->

Status: active · started 2026-12-26 14:02 · updated 2026-12-26 16:33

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
