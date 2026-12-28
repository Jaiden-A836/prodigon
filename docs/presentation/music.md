# Music

The soundtrack is composed while you play by a small step sequencer, and follows
the danger on screen. Code: `audio/music.rs`; the intensity rule is `direct` in
`audio.rs`. There is deliberately no continuous drone.

## Pieces

Each screen has its own piece (`Theme`). The intensity levels below belong to the
fight's piece.

| Piece | Plays on | Tempo | Character |
|---|---|---|---|
| Battle | in game | 112 | follows the danger |
| Base | the Bastion, including its station panels and pause; enemies never change it | 66 | pad chords, a slow bell tune, a smith's anvil |
| Menu | main menu, and settings or saves opened from it | 84 | eight-bar bell tune over a slow march |
| Intro | [opening film](intro.md), with Battle from 35 to 82 s | 70 | clock ticks and a drum that grows |
| Paused | pause and station panels outside the base | 60 | faint pulse and far bells |
| Cleared | sector won, debrief | 96 | a rising bell figure and its answer |
| Death | game over | 56 | a blow, four falling tolls, then a lone bell |

Changing piece fades the old notes in about a third of a second. Resuming from
pause keeps the fight's level; coming from the menu, intro or death starts from
calm.

## Basics

| Property | Value |
|---|---|
| Fight tempo | 112 BPM |
| Steps | 16 per bar (one fight bar is about 2.14 s) |
| Phrase | 4 bars, then a new riff and drum groove |
| Scale | Phrygian |
| Root | E2 (82.41 Hz), transposed by place |
| Output level | 0.55 before the volume sliders |

## Key

| Region | Semitones from E | Region | Semitones from E |
|---|---|---|---|
| Foundry | 0 | Cathedral | -7 |
| Pumpworks | -3 | Ash Fields | +2 |
| Cold Store | +5 | Hospital | -3 |
| Undercroft | -5 | | |

Arena runs cycle by sector: E, D, G, C.

## Intensity

Dead and sleeping monsters do not count.

| Level | Chosen when (first match from the top) |
|---|---|
| Calm | no active enemies |
| Frenzy | 6 or more within 14 units, or an anchor with 3 or more enemies active |
| Combat | any within 14 units, 4 or more active, or damaged in the last 3 s |
| Alert | enemies active but none of the above |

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
| Frenzy | busier drums, extra hats, chugs on every riff note, high bells and crashes |

## Instruments

All are synthesised once at startup.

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
Frenzy and back, and `music-<name>.wav` for each other piece
([sound effects](sound-effects.md#listening-without-playing)). Tests check that
the level follows the danger, that the calm score leaves silence and that every
piece plays without clipping.
