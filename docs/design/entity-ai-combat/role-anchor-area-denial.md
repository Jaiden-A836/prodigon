# Role 3 – Anchor / Area-Denial

## Role Philosophy

Anchors exist to control space and lock lanes. They do not chase the player around the arena; they force the player to either displace, use a specific counter-ability, or accept restricted movement. Their presence changes the geometry of the fight.

They are the “terrain” of an encounter. Removing an Anchor is a high-value objective that yields a major burst heal and opens previously denied space.

## Design Goals

- Movement is slow and ponderous by design.  
- Attacks are large, slow, and highly telegraphed AOE or heavy barrages.  
- Long recovery is mandatory so that successfully baiting an Anchor feels powerful.  
- Burst heal on death reinforces that removing an Anchor is a high-value objective.

## AI Parameters

### Movement
- Slow, deliberate locomotion.  
- Prefers to anchor to a specific sector or choke point rather than pursue.  
- Repositioning only occurs when the director forces a new sector ownership or when the player has completely left the Anchor’s influence zone for an extended period.

### Attacks
- AOE sweeps, ground hazards, or heavy ranged barrages.  
- Large effect radius or long duration.  
- Extremely clear telegraph phase.

## State Loop (Detailed)

```
[IDLE / HOLD]
  - Stands in assigned sector
  - Scans for players inside influence radius
  └─► player enters influence or director signal
[APPROACH / WIND-UP]
  - Heavy, obvious telegraph animation
  - May take a single ponderous step if needed
  - Long duration – player has ample time to leave the zone
[EXECUTION]
  - Area-denial wave, hazard placement, or heavy barrage
  - Effect persists for a short time after the animation ends
[RECOVERY]
  - Long animation reset
  - Completely vulnerable
  - Player can freely punish or reposition
[COOLDOWN]
  - Returns to HOLD in the same sector
```

## Spatial Control Rules

- An Anchor’s influence radius is larger than its attack radius.  
- While an Anchor is in HOLD or COOLDOWN, the player can safely operate just outside the attack radius.  
- Once WIND-UP begins, the player must either leave the zone or accept the incoming denial effect.  
- Ground hazards left by Anchors should be readable (distinct oxidized-copper or sulfur-yellow visual language) and temporary.

## Tuning Levers

| Parameter           | Effect on Feel                       | Recommended Range |
|---------------------|--------------------------------------|-------------------|
| Influence radius    | How early the player feels pressure  | Large             |
| Attack radius/shape | How much space is actually denied    | Medium-large      |
| Wind-up duration    | How much time the player has to react| Long              |
| Recovery duration   | How rewarding a successful bait is   | Very long         |
| Hazard lifetime     | How long the denial persists         | Short-medium      |
| Movement speed      | How “anchored” the unit feels        | Very low          |

## Implementation Notes

- Anchors should almost never pathfind aggressively. Their pathing budget can be near zero.  
- Visual silhouette and audio should make an Anchor unmistakable even at distance.  
- When multiple Anchors exist, their sectors should be designed so that the player cannot simply stand in a safe pocket forever; pressure from Fodder and Duelists forces movement between denial zones.  
- Anchor executions are one of the two sources of major burst healing.

---

## As Built

What the current game does. The text above is the original intent.

The first Anchor, the **Hulk**, holds a post and uses a jumpable shockwave or a
line of hazard patches. More Anchors have joined it, along with a fourth role,
Support; see the [roster](../../game/monsters/roster.md).
