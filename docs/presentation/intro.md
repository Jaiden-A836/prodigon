# Intro

A 90 second film about how the war began, staged with the game's own monsters,
people and effects on sets built far from the playing field. Code:
`intro.rs`, `intro/cinema.rs` (shots, cast, cues) and `ui/intro.rs` (overlays).

## When it plays

| Request | Film |
|---|---|
| New War | always |
| Play, or loading a save | only if that save has not finished its arrival |

The film hands over to the game in the base. The save counts the intro as seen
only once the arrival that follows is over, so quitting before then plays the
film again.

Holding Space, Left Shift or the left mouse button for 0.6 s skips the film (not
the arrival). These three are fixed and ignore your key bindings. The cursor is
hidden.

## Overlays

| Part | Behaviour |
|---|---|
| Letterbox | black bars, each 12% of the height |
| Fades | each shot comes up from black over 0.7 s and returns over 0.5 s |
| Caption | centred in the lower bar, typed at 34 letters a second, starting 0.6 s in |
| Title | the wordmark fades in over 1.2 s, from 85 s |
| Skip hint | `[HOLD SPACE TO SKIP]` at top right, with a gauge while held |

## Shots

| Time (s) | Caption | On screen |
|---|---|---|
| 0..11 | EARTH. THE YEAR THE DIGGERS WENT TOO DEEP. | four survivors swinging pickaxes at rock beside a glowing crack under a timber frame |
| 11..23 | UNDER THE ROCK THEY FOUND PRODIGON, A MACHINE MADE TO RAISE THE DEAD. | a fire heart in an iron frame, with turning gears and pumping pistons |
| 23..35 | THEY WOKE IT. IT HAS NEVER STOPPED. | six monsters get up one after another |
| 35..48 | IN ONE WINTER THE CITIES FELL. EVERY BODY IT REACHED GOT UP AGAIN. | 22 monsters advance down a street while four survivors run |
| 48..61 | THE LAST OF US BUILT THE BASTION ON THE LID OF THE PIT. | five Vanguards fire from a barricade and nine chargers are cut down |
| 61..72 | AND IT FORGED THE VANGUARDS TO GO DOWN AND TAKE THE DARK BACK. | three Vanguards and the Marshal against six chargers |
| 72..82 | DOWN THERE, SOMETHING HAS LEARNED TO FIGHT THEM. | two Vanguards fire on a Furnace Titan in its lair |
| 82..90 | TONIGHT THE GATE IS STIRRING. WAKE UP. | the glowing gate, the Gatekeeper and three creeping Gnashers |

## Camera

The camera eases (smoothstep) from the first point to the second over each shot.
Positions are relative to the set, as (x, height, z). From 35 to 82 s it also
shakes slightly.

| Shot (s) | Eye | Looking at |
|---|---|---|
| 0 | (-5, 2.8, 4.5) → (2, 1.9, 2.6) | (0, 1, -3.5) → (0, 1.1, -3.5) |
| 11 | (0, 1.2, 17) → (0, 4.5, 8) | (0, 3, 0) → (0, 5.5, -3) |
| 23 | (4, 0.7, 4) → (-2, 2.2, 5) | (0, 0.8, -2) → (0, 1.5, -3) |
| 35 | (2.5, 1.8, 9) → (1, 2.8, 13) | (0, 1.2, -5) → (0, 1, -1) |
| 48 | (4.8, 3.4, 7) → (2.8, 2.6, 5) | (-0.5, 1, -3) → (-1, 1.1, -5) |
| 61 | (-4.6, 2.2, 3.5) → (-1.6, 2.1, 4) | (0.5, 1.3, -5) → (0, 1.5, -7) |
| 72 | (1.2, 0.8, 6.5) → (-0.4, 1.1, 4) | (0, 2.2, -4) → (0, 2.6, -4) |
| 82 | (0, 1.9, 7.5) → (0, 1.7, 3) | (0, 2.2, -4) → (0, 2, -4) |

## Staging

- Poses step ten times a second, as in play.
- Vanguards turn to the nearest target still standing and lower their guns when
  there is none. They fire every 0.4 s, drawing blood on the target.
- Chargers fall at set times, short of the line. The marching dead stop before
  they reach the camera, and running survivors stay ahead of it.
- Embers rise throughout. Shells burst at about 40, 46, 52, 56.5, 59.5, 64, 68,
  71.4 and 80 s.

## Sound

The intro has its own [music](music.md), and switches to the battle piece from 35
to 82 s. Gunfire (the Stub's report), gibs and blasts follow the action. The
other cues:

| Time (s) | Sound | Time (s) | Sound |
|---|---|---|---|
| 0.2 | drip | 35.2 | alarm |
| 2.0, 3.3, 5.0 | clunk | 37.0 | Gnasher cry |
| 7.6 | impact | 40.0, 46.0 | explosion |
| 9.0 | groan | 43.0 | Retcher cry |
| 11.2 | gate | 71.4 | explosion |
| 13.0 | hiss | 72.4, 78.0 | Hulk cry |
| 15.5 | clunk | 75.0, 80.0 | slam |
| 18.0 | rise | 82.2 | gate |
| 21.0 | alarm | 84.0 | alarm |
| 23.5 | groan | 86.5 | Gnasher cry |
| 25.0 | rise | 88.0 | breath |
| 27.0, 29.5, 32.0 | Gnasher, Warden, Hulk cries | | |
