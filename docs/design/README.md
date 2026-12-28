# Prodigon Design Documentation

**Project:** Prodigon  
**Document Version:** 2.0 (Expanded + New Systems)  
**Status:** Foundational Design Specs  

This package contains the fully expanded and reorganized design specifications for *Prodigon*. All original core systems, philosophies, and constraints have been preserved and elaborated. New systems (Regenerating Plating Buffer, Game States & Flow, UI/HUD Layouts, Title & Logo, Intro Sequence) have been integrated with matching depth and consistency.

## Documents

| Area | Spec | Status | Current behaviour |
|---|---|---|---|
| Overview | [Design overview](overview.md) | Built differently | [overview](../guide/overview.md), [missions](../game/missions.md), [campaign](../game/campaign.md), [base and story](../game/base-and-story.md) |
| Architecture | [Core architecture](core-architecture/game-architecture-overview.md) | Built | [architecture](../engineering/architecture.md) |
| Combat | [State machine](entity-ai-combat/entity-state-machine.md) | Built | [monsters](../game/monsters/README.md) |
| Combat | [Fodder](entity-ai-combat/role-fodder-pressure.md) | Built | [roster](../game/monsters/roster.md) |
| Combat | [Duelist](entity-ai-combat/role-duelist-precision.md) | Built | [roster](../game/monsters/roster.md) |
| Combat | [Anchor](entity-ai-combat/role-anchor-area-denial.md) | Built | [roster](../game/monsters/roster.md), [bosses](../game/monsters/bosses.md) |
| Combat | [Combat feel](entity-ai-combat/combat-feel-and-feedback.md) | Built differently | [combat](../game/combat.md), [effects](../presentation/effects.md), [animation](../presentation/models-and-animation.md) |
| Combat | [Future enemies](entity-ai-combat/future-enemy-concepts.md) | Built | [roster](../game/monsters/roster.md) |
| Weapons | [Arsenal](weapons/arsenal-design.md) | Built differently | [weapons](../game/weapons.md), [gear](../game/gear.md) |
| Levels | [Arena design](level-design/arena-design.md) | Built differently | [levels](../game/levels.md), [sectors](../game/sectors.md) |
| Global systems | [Threat and healing](global-systems/threat-aggro-and-healing-rules.md) | Built differently | [combat](../game/combat.md), [tuning](../game/tuning.md) |
| Global systems | [Plating](global-systems/regenerating-plating-buffer.md) | Built | [combat](../game/combat.md) |
| Flow and input | [Game states](game-flow/game-states-and-flow.md) | Built differently | [overview](../guide/overview.md), [settings and saves](../guide/settings-and-saves.md) |
| Flow and input | [Controls](controls-input/control-scheme-and-input-matrix.md) | Built differently | [controls](../guide/controls.md) |
| Look and sound | [Render pipeline](visual-render/retro-render-pipeline.md) | Built differently | [rendering](../presentation/rendering.md) |
| Look and sound | [UI and HUD](ui-hud/ui-and-hud-layout.md) | Built differently | [UI and HUD](../presentation/ui-and-hud.md) |
| Look and sound | [Intro](intro-sequence/intro-sequence-spec.md) | Built differently | [intro](../presentation/intro.md) |
| Look and sound | [Title and logo](branding/title-and-logo-design.md) | Built | [UI and HUD](../presentation/ui-and-hud.md) |
| Look and sound | [Audio](audio/audio-design.md) | Built differently | [sound effects](../presentation/sound-effects.md), [music](../presentation/music.md) |

Unbuilt ideas and open questions are in the [roadmap](roadmap.md).

## Design Pillars (Preserved & Extended)

1. **Deterministic, readable combat** – Finite State Machines only. No behavior trees. Player can learn and exploit telegraphs.
2. **Three-phase attack cycle** – Approach / Execution / Recovery is sacred across every enemy role.
3. **Spatial literacy** – True 3D first-person with physical presence, sightlines, and gun-bash hitboxes.
4. **Retro aesthetic with modern discipline** – Quake 1 software-renderer feel achieved through deliberate non-PBR techniques.
5. **No dynamic aggro tables** – Targeting is proximity + phase-gate only. Predictability is a feature.
6. **Aggression is rewarded** – Chip heals on fodder, burst heals on elite kills. Plating is a passive safety net only.
7. **Minimal friction flow** – Instant state transitions, mouse-first menus, zero clutter HUD, ultra-fast retry loop.
8. **Industrial minimalism** – Every UI element serves an immediate mechanical purpose. Center screen stays open for combat.

## Naming Convention

All directories and files use kebab-case. Role names (Fodder, Duelist, Anchor) remain conceptual labels for clarity. ASCII wireframes are preserved exactly where they demonstrate layout intent.

## How to Use These Specs

These are design intent, not a description of the game. Status says how the
current game compares:

- **Built**: it works as the spec intends, possibly with additions.
- **Built differently**: it exists but departs from the spec.
- **Not built**: none of it is in the game. No spec is in this state today.

Many specs end with an **As Built** note or a list of ideas not yet built. The
[style guide](../quake-style-guide.md) wins on look, feel and sound, and the
[reference docs](../README.md) describe the code.
