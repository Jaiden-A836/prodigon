# Sectors (the Pit)

Sectors are the endless wave mode. They are still in the game: in
[the Bastion](base-and-story.md), use The Pit and press Drop In. Campaign levels
are [missions](missions.md). Source: `crates/prodigon-sim/src/director.rs`,
`arena.rs` and `hazards.rs`.

A run starts at sector 1 with your current loadout and plating. No iron is
earned and nothing is lost on death. Kills still count toward your records and
the firing range. There is no recall.

## Flow

```mermaid
sequenceDiagram
    participant D as Director
    participant P as Player
    D->>P: Wave 1
    D->>P: Wave 2
    D->>P: Wave 3, from behind
    P->>D: last enemy dies
    D->>P: Sector cleared
    P->>D: Interact at the terminal
    D->>P: Next sector
```

- Enemies of a wave appear 0.22 s apart, and no more than 16 are alive at once.
- Each enemy waits 0.6 to 1.1 s after appearing before it acts.
- The next wave opens 1.2 s after two or fewer enemies remain.
- A spawn uses the farther of two random points of its wave. Hulks take anchor
  posts, preferring one at least 6 m from you.
- Wave 1 enters from the far side, wave 2 from the sides, wave 3 mostly from
  behind the start.

## Wave sizes

Listed as Gnashers / Retchers / Wardens / Hulks.

| Sector | Wave 1 | Wave 2 | Wave 3 | Total |
| --- | --- | --- | --- | --- |
| 1 | 7/0/0/0 | 6/2/0/0 | 6/0/1/0 | 22 |
| 2 | 8/2/0/0 | 7/2/2/0 | 7/1/2/1 | 32 |
| 3 | 9/2/0/0 | 8/2/2/0 | 8/1/2/1 | 35 |
| 4 | 10/3/0/0 | 9/3/2/1 | 9/2/3/1 | 43 |
| 5 | 11/3/0/0 | 10/3/2/1 | 10/2/3/1 | 46 |
| 8 and up | 13/5/0/0 | 12/5/3/1 | 12/4/5/2 | 62 |

## Arenas

Every arena is a 40 m square with 7 m walls. Three hand-drawn layouts repeat in
order.

| Sectors | Name | Shape | Slag pools | Barrels |
| --- | --- | --- | --- | --- |
| 1, 4, 7… | Relay Hall | Four tall pillars, scattered crates, a corner platform | One corner | 5 |
| 2, 5, 8… | Furnace Lanes | Long low walls forming lanes, two back platforms | Three | 5 |
| 3, 6, 9… | Gantry Core | Stepped central dais, four thick pillars | Two side strips | 4 |

Platforms rise in 0.4 m steps, and steps up to 0.45 m are walked up. Crates
1.2 m high can be jumped onto.

## Barrels

- 20 damage lights a 0.12 s fuse.
- The blast has a 5 m radius and 110 damage, and follows the
  [explosion rules](combat.md#explosions).
- Press interact or bash near one you are facing to roll it at 15 m/s. A fast
  barrel explodes on the first enemy or wall it meets.
- Barrels return when a new sector starts.

## Slag

Standing in a pool burns for 16 damage per second. Jumping over it is safe.
Enemies are not harmed. Where ground hazards overlap, only the strongest one
applies.

## Mutators

From sector 2, each sector rolls one of two with equal odds. Both stop when the
sector is cleared.

| Mutator | Effect |
| --- | --- |
| Atmospheric Venting | Every 8.5 s, three floor vents flood a 3 m circle: 0.8 s warning, then 2.5 s at 6 damage per second |
| Blackout | The hall loses most of its light (visual only) |

## Terminal

Once the sector is cleared, walk to the terminal on the far wall and press
interact within 2.8 m. You move to the next sector's start, and projectiles and
hazards are removed. Health, plating, kills and cooldowns carry over.

## Difficulty

Besides larger waves and mutators, damage to you is multiplied by
`1 + 0.12 × (sector − 1)`, capped at 2.4 from sector 13. Enemy health and speed
do not change.

| Sector | 1 | 3 | 5 | 8 | 10 | 13+ |
| --- | --- | --- | --- | --- | --- | --- |
| Threat | 1.00 | 1.24 | 1.48 | 1.84 | 2.08 | 2.40 |

## See also

[Base and story](base-and-story.md) · [Missions](missions.md) ·
[Monsters](monsters/README.md) · [Combat](combat.md) · [Tuning](tuning.md) ·
[Music](../presentation/music.md) · [Testing](../engineering/testing.md)
