# Audio Design

Design intent for music and sound. How the current game does it is in
[sound effects](../../presentation/sound-effects.md) and
[music](../../presentation/music.md); the standing rules are in the
[style guide](../../quake-style-guide.md).

## Goals

- Sound carries information first: a player with eyes on one enemy should know
  what the others are doing.
- Nothing drones. Silence is part of the score and makes the next hit land.
- Every action the player takes answers back within the same frame.
- Gritty, close and industrial. No clean synthetic beeps.

## Priority when the mix is busy

1. Enemy wind-ups and incoming attacks.
2. The player taking damage.
3. The player's weapon and hit confirmation.
4. Kills, gibs and explosions.
5. Footsteps, idle voices and room sounds.
6. Music.

A lower line never masks a higher one.

## Shape of an effect

Every effect is built in layers:

| Layer | Job |
|---|---|
| Transient | the first few milliseconds that make it read as a hit |
| Body | pitch and weight, the part that identifies the source |
| Tail | the room it happened in |

Repeated effects need several takes and a little pitch variation.

## Voices

Each monster owns a register so it can be told apart without looking.

| Monster | Voice |
|---|---|
| Gnasher | quick, high, snapping |
| Retcher | wet, gurgling, bubbling |
| Warden | clipped, metallic, radio-hard |
| Hulk | very low, long, shaking |

## Music

- Built from parts that share one tempo and key, added as danger rises.
- Changes land on the beat, never mid-note.
- Calm is mostly space: a few notes, then quiet.
- Each sector may shift key so a long run does not wear out one loop.

## Ideas not yet built

- A short sting when a wave opens or the sector is cleared.
- Surface-specific footsteps (grating, plate, stone, slag).
- Muffled world sound while health is very low.
- Separate music and effects volume ducking under wind-up cues.
- A distinct theme for every fifth sector.
