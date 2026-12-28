# Game States and Flow Specification

> Superseded in part: the built game is described in [overview](../../guide/overview.md).

## 1. Design Philosophy

- **Minimal Friction**  
  State transitions must be immediate. No heavy loading screens, lengthy animations, or bloated sub-menus that separate the player from combat.

- **Single Source of Truth**  
  Only one primary state is active at a time. The game simulation, input capture, audio levels, and UI overlays all respond directly to whichever state is currently active.

- **Shared Settings**  
  Rather than duplicating options screens for the title menu and the pause menu, a single Settings state remembers where the player came from and returns them there cleanly.

- **Modern Mouse-First Navigation**  
  Menus are designed primarily for standard mouse interaction (hover states, clickable buttons, sliders, and toggles). Keyboard shortcuts (Enter, Escape, R, Space) remain supported as convenient secondary accelerators.

## 2. State Definitions

### Main Menu
- **Purpose:** Entry point into the game and immediate tone-setter.  
- **Simulation & Camera:** An atmospheric, live 3D camera slowly orbits or pans through an idle industrial room node. No enemies or combat ticks run in the background.  
- **Input & Cursor:** Mouse cursor is unlocked, visible, and drives all menu interaction. Keyboard shortcuts (Enter to start) act as optional conveniences.  
- **Interface:** Stripped-down overlay presenting only clickable buttons for Play, Settings, and Quit. Title/logo is anchored above the button stack (see branding docs).

### In-Game
- **Purpose:** Core active gameplay state.  
- **Simulation & Camera:** Full game simulation runs at normal speed (player movement, enemy state machines, Director spawns, mutators, combat timers, Plating regeneration).  
- **Input & Cursor:** Mouse cursor is locked to the center of the window for first-person aiming. All combat and movement inputs are active.  
- **Interface:** Minimalist diegetic/HUD overlay (Health + Plating buffer, active weapon slot, grenade cooldown, sector indicator, optional mutator tag).

### Paused
- **Purpose:** Safe interruption during a run.  
- **Simulation & Camera:** World simulation and cooldown timers are completely frozen. The last rendered frame remains visible behind a dark, desaturated overlay.  
- **Input & Cursor:** Mouse cursor is unlocked for clicking menu buttons. Gameplay inputs are ignored except Escape to quickly resume.  
- **Interface:** Clean list of clickable buttons: Resume, Restart Run, Settings, Return to Main Menu.

### Settings
- **Purpose:** Centralized configuration for player comfort and hardware.  
- **Simulation & Camera:** Inherits the frozen state of whichever screen opened it (idle pan if opened from Main Menu; frozen arena frame if opened from Paused).  
- **Input & Cursor:** Mouse cursor is unlocked for direct interaction with sliders, dropdowns, toggles, and keybind fields. Escape steps back cleanly.  
- **Interface:** Organized into three lean categories (Audio / Quality / Controls). See UI layout docs for exact tab wireframes.  
- **Return Behavior:** Tracks whether it was launched from the Main Menu or the Pause Menu so closing Settings always steps back to the exact previous screen.

### Game Over
- **Purpose:** Brief feedback and ultra-fast retry loop upon player death.  
- **Simulation & Camera:** On death, the frame freezes and desaturates briefly (≈0.5–1.0 s) paired with a blunt impact sound, preventing disorienting snap-resets.  
- **Input & Cursor:** Mouse cursor is unlocked to click Retry or Main Menu. Optional keyboard shortcuts (Enter / R / Space to retry; Escape to exit to Main Menu) keep the restart loop instant.  
- **Interface:** Zero clutter. Displays only essential context (Sector Reached, Total Kills, Cause of Death) alongside clear clickable Retry and Main Menu buttons. A simple retro skull icon may sit above the kill count.

## 3. State Transitions

```
Launch Game ──────────────────────────────► Main Menu

Main Menu ──(Play / Enter)────────────────► In-Game (Fresh Run)
Main Menu ──(Settings)────────────────────► Settings ──(Back/Esc)──► Main Menu
Main Menu ──(Quit)────────────────────────► Close Application

In-Game ──(Escape)────────────────────────► Paused
In-Game ──(Health Depleted)───────────────► Game Over

Paused ──(Resume / Escape)────────────────► In-Game
Paused ──(Restart)────────────────────────► In-Game (Fresh Run)
Paused ──(Settings)───────────────────────► Settings ──(Back/Esc)──► Paused
Paused ──(Return to Main Menu)────────────► Main Menu

Game Over ──(Retry / R / Space / Enter)───► In-Game (Fresh Run)
Game Over ──(Main Menu / Escape)──────────► Main Menu
```

## 4. Additional Rules

- A “Fresh Run” always restores full base Health and full Plating buffer, resets all cooldowns, and places the player at the start of Sector 1 (or the appropriate entry point).  
- The intro sequence (see intro-sequence docs) plays only on a true New Game / first launch of a save. All Restart and Retry paths skip the intro and go straight into gameplay.  
- Settings changes that affect rendering (Vertex Jitter, FOV, resolution, etc.) are applied immediately on “Apply / OK” and persist across sessions.  
- No state ever runs combat simulation in the background while a menu is open.

---

## As Built

What the current game does. The text above is the original intent.

All the states exist, plus Intro, base station panels, a mission debrief and a
saved-games list. Losing window focus also pauses. Game over shows kills and
cause of death, with the sector reached in the Pit or a note that what you
carried is lost on a mission. It offers Return to Base and Main Menu after
0.8 s. See [game overview](../../guide/overview.md).
