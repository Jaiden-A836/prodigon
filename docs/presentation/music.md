# Music

The soundtrack is composed while you play by a small step sequencer, and follows
the danger on screen. Code: `audio/music.rs`; the intensity rule is `direct` in
`audio.rs`. There is deliberately no continuous drone.

## Pieces

Each screen has its own piece (`Theme` in `audio/music.rs`). The intensity levels
below belong to the fight's piece.

| Piece | Plays on | Tempo | Character |
|---|---|---|---|
| Battle | in game | 112 | follows the danger |
| Base | the Bastion; enemies never change it | 66 | slow and low |
| Menu | main menu and its settings | 84 | eight-bar bell tune over a slow march |
| Intro | opening film, turning to Battle for its fighting shots | 70 | clock ticks and a drum that grows |
| Paused | pause and its settings | 60 | faint pulse and far bells |
| Cleared | sector won | 96 | rising figure |
| Death | game over | 56 | a blow, four falling tolls, then a lone bell |

Changing piece fades the old notes in about a third of a second. Resuming from
pause keeps the fight's level; a new run starts from calm. `--render-audio` writes
each piece as `music-<name>.wav`.

## Basics

| Property | Value |
|---|---|
| Tempo | 112 BPM |
| Steps | 16 per bar (one bar is about 2.14 s) |
| Phrase | 4 bars, then a new riff and drum groove |
| Scale | Phrygian |
| Root | E2 (82.41 Hz), transposed by sector |
| Output level | 0.55 before the volume sliders |

## Key by sector

| Sector | 1 | 2 | 3 | 4 |
|---|---|---|---|---|
| Key | E | D | G | C |

The cycle then repeats.

## Intensity

| Level | Chosen when (first match from the top) |
|---|---|
| Calm | no living enemies |
| Frenzy | 6 or more enemies within 14 units, or an anchor alive with 3 or more enemies |
| Combat | any enemy within 14 units, 4 or more alive, or damaged in the last 3 s |
| Alert | enemies alive but none of the above |

### Changing level

- **Up:** on the next beat. A jump from Calm or Alert into Combat or higher also
  adds a crash and a metal hit, and composes a new riff.
- **Down:** one level at a time, at a bar line, after at least 3 s of lower
  danger.

## What each level plays

| Level | Parts |
|---|---|
| Calm | occasional pad chords, sparse bells and a rare low tom; mostly silence |
| Alert | two kicks a bar, off-beat hats, a sparse bass pulse, a distant anvil |
| Combat | full drum groove, eighth-note hats, bass riff, chugged chords left and right, anvil; a tom fill ends each phrase |
| Frenzy | busier drum patterns, extra hats, chugs on every riff note, high bells and crashes |

## Instruments

All are sampled from synthesis once at startup.

| Instrument | Made from |
|---|---|
| Kick | falling sine, driven |
| Snare | noise plus a 196 Hz ping |
| Hat | short high-passed noise |
| Anvil | noise into three metal resonators |
| Tom | falling sine with a little noise |
| Bass | square and saw pluck, low-passed and driven |
| Chug | four detuned saws and noise, heavily driven |
| Pad | slow swell of saws with reverb |
| Bell | FM chime with reverb |
| Crash | long high-passed noise |

## The riff

Eight steps are chosen from the scale (the beats always sound), repeated to fill
the bar, then two notes in the second half are changed. Drum patterns come from
four Combat grooves and two Frenzy grooves.

## Hearing and testing it

`--render-audio` writes `music.wav`, which walks through Calm, Alert, Combat,
Frenzy and back ([sound effects](sound-effects.md#listening-without-playing)).
Tests check that the level follows the danger and that the calm score leaves
silence.
