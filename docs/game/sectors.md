# Sectors

Sectors are the endless mode of the Pit. Campaign levels are [missions](missions.md).

A sector is one arena and three waves of enemies. Source:
`crates/prodigon-sim/src/director.rs`, `arena.rs` and `hazards.rs`.

## Flow

```mermaid
sequenceDiagram
    participant D as Director
    participant P as Player
    D->>P: Wave 1
    Note over D: at most 2 alive
    D->>P: Wave 2
    Note over D: at most 2 alive
    D->>P: Wave 3, from behind
    P->>D: last enemy dies
    D->>P: Sector cleared
    P->>D: Interact at the terminal
    D->>P: Next sector
```

- Enemies of a wave appear 0.22 s apart, and no more than 16 are alive at once.
- Each enemy waits 0.6 to 1.1 s after appearing before it acts.
- The next wave opens when two or fewer enemies remain, 1.2 s later.
- A spawn uses the farther of two random points of its wave. Hulks appear on
  anchor posts.
- Wave 1 enters from the far side, wave 2 from the sides, wave 3 mostly from
  behind the start.

## Wave sizes

Listed as biters / spitters / Duelists / Anchors.

| Sector | Wave 1 | Wave 2 | Wave 3 | Total |
| --- | --- | --- | --- | --- |
| 1 | 7/0/0/0 | 6/2/0/0 | 6/0/1/0 | 22 |
| 2 | 8/2/0/0 | 7/2/2/0 | 7/1/2/1 | 32 |
| 3 | 9/2/0/0 | 8/2/2/0 | 8/1/2/1 | 35 |
| 4 | 10/3/0/0 | 9/3/2/1 | 9/2/3/1 | 43 |
| 5 | 11/3/0/0 | 10/3/2/1 | 10/2/3/1 | 46 |
| 8 and up | 13/5/0/0 | 12/5/3/1 | 12/4/5/2 | 62 |

## Arenas

Every arena is a 40 m square with 7 m walls. Three layouts repeat in order,
each drawn as a map of 2 m tiles.

| Sectors | Name | Shape | Slag pools | Barrels |
| --- | --- | --- | --- | --- |
| 1, 4, 7… | Relay Hall | Four tall pillars, scattered crates, a corner platform | One corner | 5 |
| 2, 5, 8… | Furnace Lanes | Long low walls forming lanes, two back platforms | Three | 5 |
| 3, 6, 9… | Gantry Core | Stepped central dais, four thick pillars | Two side strips | 4 |

Platforms rise in 0.4 m steps, and steps up to 0.45 m are walked up. Crates
1.2 m high can be jumped onto.

## Barrels

- Shooting, blasting or ramming sets one off; 20 damage lights a 0.12 s fuse.
- The blast has a 5 m radius and 110 damage, and follows the
  [explosion rules](combat.md#explosions).
- Press interact or bash near one you are facing to roll it at 15 m/s. A fast
  barrel explodes on the first enemy or wall it meets.
- Barrels return only when a new sector starts.

## Slag

Standing in a pool burns for 16 damage per second. Jumping over it is safe.
Enemies are not harmed by it. Where several ground hazards overlap, only the
strongest one applies.

## Mutators

From sector 2 on, each sector rolls one mutator with equal odds. Both stop when
the sector is cleared.

| Mutator | Effect |
| --- | --- |
| Atmospheric Venting | Every 8.5 s, three floor vents flood a 3 m circle: 0.8 s warning, then 2.5 s at 6 damage per second |
| Blackout | The hall loses most of its light (visual only) |

Anchors spawn at a post at least 6 m from you when one is free.

## Terminal

Once the sector is cleared, walk to the terminal on the far wall and press
interact within 2.8 m. This moves you to the next sector's start, removes all
projectiles and hazards, and sets out fresh barrels. Health, plating, kills and
cooldowns carry over.

## Difficulty scaling

Besides larger waves and mutators, all damage to the player is multiplied by the
sector's threat: `1 + 0.12 × (sector − 1)`, capped at 2.4 from sector 13.

| Sector | 1 | 3 | 5 | 8 | 10 | 13+ |
| --- | --- | --- | --- | --- | --- | --- |
| Threat | 1.00 | 1.24 | 1.48 | 1.84 | 2.08 | 2.40 |

Enemy health and speed do not change.

## See also

[Monsters](monsters.md) · [Combat](combat.md) · [Tuning](tuning.md) ·
[Rendering](../presentation/rendering.md) ·
[Music](../presentation/music.md) ·
[Testing](../engineering/testing.md) ·
[Adding content](../engineering/adding-content.md)
