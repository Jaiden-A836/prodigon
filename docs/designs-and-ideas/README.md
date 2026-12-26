# Prodigon Design Documentation

**Project:** Prodigon  
**Document Version:** 2.0 (Expanded + New Systems)  
**Status:** Foundational Design Specs  

This package contains the fully expanded and reorganized design specifications for *Prodigon*. All original core systems, philosophies, and constraints have been preserved and elaborated. New systems (Regenerating Plating Buffer, Game States & Flow, UI/HUD Layouts, Title & Logo, Intro Sequence) have been integrated with matching depth and consistency.

## Documents

| Area | Specs |
|---|---|
| Overview | [design overview](overview.md), [roadmap](roadmap.md) |
| Architecture | [core architecture](core-architecture/game-architecture-overview.md) |
| Enemies and combat | [state machine](entity-ai-combat/entity-state-machine.md), [fodder](entity-ai-combat/role-fodder-pressure.md), [duelist](entity-ai-combat/role-duelist-precision.md), [anchor](entity-ai-combat/role-anchor-area-denial.md), [combat feel](entity-ai-combat/combat-feel-and-feedback.md), [future enemies](entity-ai-combat/future-enemy-concepts.md) |
| Weapons | [arsenal](weapons/arsenal-design.md) |
| Levels | [arena design](level-design/arena-design.md) |
| Global systems | [threat and healing](global-systems/threat-aggro-and-healing-rules.md), [plating](global-systems/regenerating-plating-buffer.md) |
| Flow and input | [game states](game-flow/game-states-and-flow.md), [controls](controls-input/control-scheme-and-input-matrix.md) |
| Look and sound | [render pipeline](visual-render/retro-render-pipeline.md), [UI and HUD](ui-hud/ui-and-hud-layout.md), [intro](intro-sequence/intro-sequence-spec.md), [title and logo](branding/title-and-logo-design.md), [audio](audio/audio-design.md) |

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

These are design intent. Most end with an **As Built** section noting what the
game does today. The [style guide](../quake-style-guide.md) wins on look, feel
and sound, and the [reference docs](../README.md) describe the code.
