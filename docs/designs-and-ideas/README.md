# Prodigon Design Documentation

**Project:** Prodigon  
**Document Version:** 2.0 (Expanded + New Systems)  
**Status:** Foundational Design Specs  

This package contains the fully expanded and reorganized design specifications for *Prodigon*. All original core systems, philosophies, and constraints have been preserved and elaborated. New systems (Regenerating Plating Buffer, Game States & Flow, UI/HUD Layouts, Title & Logo, Intro Sequence) have been integrated with matching depth and consistency.

## Directory Structure (kebab-case, no numeric prefixes)

```
prodigon-design-docs/
├── README.md
├── core-architecture/
│   └── game-architecture-overview.md
├── entity-ai-combat/
│   ├── entity-state-machine.md
│   ├── role-fodder-pressure.md
│   ├── role-duelist-precision.md
│   └── role-anchor-area-denial.md
├── visual-render/
│   └── retro-render-pipeline.md
├── controls-input/
│   └── control-scheme-and-input-matrix.md
├── global-systems/
│   ├── threat-aggro-and-healing-rules.md
│   └── regenerating-plating-buffer.md
├── game-flow/
│   └── game-states-and-flow.md
├── ui-hud/
│   └── ui-and-hud-layout.md
├── branding/
│   └── title-and-logo-design.md
└── intro-sequence/
    └── intro-sequence-spec.md
```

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

Treat these documents as the source of truth. The short original constraints remain the invariants; the expanded text is the guidance, rationale, edge-case handling, and implementation notes around them.