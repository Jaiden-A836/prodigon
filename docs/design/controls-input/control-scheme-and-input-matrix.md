# Prodigon – Control Scheme & Input Matrix

## Design Intent

Controls are built around continuous mobility and intentional positioning. Strafing while firing is the primary defensive tool. Melee is a deliberate, high-commitment action that requires the player to close the gap inside weapon thresholds. There is no ammo management; weapons are static tools with cooldowns expressed through positioning and rhythm rather than resource counters.

## 1. Movement Layer

| Action         | Binding       | Notes                                   |
|----------------|---------------|-----------------------------------------|
| Forward        | W             |                                         |
| Reverse        | S             |                                         |
| Strafe Left    | A             | Primary defensive movement              |
| Strafe Right   | D             | Primary defensive movement              |
| Sprint         | Left Shift    | Linear velocity boost only; no air dash |
| Jump           | Spacebar      | Grounded vaulting                       |
| Slide / Crouch | Left Control  | Lowers profile / drops elevation        |

**Synergy Rule**  
Strafing is the primary defense. The player is expected to maintain lateral mobility while firing. Standing still is deliberately punished by Duelist and Anchor designs.

## 2. Combat Layer

| Action             | Binding            | Notes                                 |
|--------------------|--------------------|---------------------------------------|
| Primary Fire       | Left Mouse Button  |                                       |
| Secondary Utility  | Right Mouse Button |                                       |
| Melee Attack       | F                  | Dedicated kinetic gun-bash            |
| Grenade Deployment | Q                  | Timed cooldown explosive              |
| Reload             | N/A                | Static weapons; zero ammo management  |

**Melee Design**  
Gun-bash is a high-commitment, short-range action. It requires the player to intentionally close inside the weapon’s effective threshold. It is the primary tool for interrupting Fodder lunges and punishing Recovery states.

## 3. Arsenal Management

| Action          | Binding |
|-----------------|---------|
| Select Weapon 1 | 1       |
| Select Weapon 2 | 2       |
| Select Weapon 3 | 3       |

Weapons are distinct tools with different optimal ranges and recovery profiles. Switching is free and instantaneous; the skill expression is in choosing the right tool for the current spatial situation rather than managing magazines.

## 4. Director & Utility

| Action                      | Binding | Notes                               |
|-----------------------------|---------|-------------------------------------|
| Interact / Override         | E       | Terminals, heavy object interaction |
| System / Pause Menu         | Escape  |                                     |
| Director Telemetry / UI Toggle | Tab  | Optional debug / status overlay     |

## 5. Movement & Combat Synergy Rules (Expanded)

1. **Strafing is primary defense**  
   Lateral movement while firing is the expected baseline. Many enemy attacks are designed around the assumption that a skilled player is already strafing.

2. **Melee requires intentional positioning**  
   Players must close the gap inside weapon thresholds. Melee is never a free “get-off-me” button; it is a spatial commitment.

3. **Equipment cooldowns are immutable ticks**  
   Strategy is built around cycling weapons and positioning rather than waiting for a cooldown timer to finish. The player should feel they are managing space and timing, not resource bars.

4. **No dynamic aggro overrides**  
   All targeting continues to respect phase boundaries and proximity. Input actions never generate artificial threat that would cause enemies to break their deterministic behavior.

5. **Plating is completely passive**  
   No button, consumable, or resource management is required for the regenerating Plating buffer. It is pure safety-net feedback.

## Implementation Notes

- Mouse look and keyboard movement should feel immediate; any input lag is hostile to the intended kinetic rhythm.  
- Slide can be used both for profile reduction and as a short-distance repositioning tool.  
- The absence of reload is intentional: it removes a common interruption and keeps focus on spatial decision-making.  
- Hold-to-skip on the intro sequence reuses Space / Left Click / Left Shift so the same physical keys remain consistent.

---

## As Built

What the current game does. The text above is the original intent.

The movement and combat keys in the tables are the defaults and can be rebound.
Pause (Esc) and telemetry (Tab) are fixed. Differences:

- Added: a fourth weapon slot (4), dash (V) and grapple (G, needs the grapple
  module).
- Secondary fire depends on the weapon.
- E also uses stations and world objects; E and the gun-bash shove barrels.

See [controls](../../guide/controls.md) and [weapons](../../game/weapons.md).
