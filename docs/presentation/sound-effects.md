# Sound effects

Every sound is synthesised at startup. Code: `audio.rs`, `audio/synth.rs`,
`audio/mixer.rs`. The soundtrack is described in [music](music.md).

## Path of a sound

```text
SimEvent ─┐
UI click ─┼─> Cue (effect, position, gain, pitch, delay) ─> mixer command ─> output
ambience ─┘
```

## Synthesis

Effects are rendered to mono buffers at 32 kHz from noise, oscillators, pitched
thumps, resonant metal clangs, wet splats and formant voices, then filtered,
driven, given a reverb tail and normalised.

| Block | Makes |
|---|---|
| `burst` | filtered noise hit |
| `thump` | falling sine |
| `clang` | four inharmonic resonances; metal |
| `splat` | wobbling filtered noise; flesh |
| `cry` | buzz and breath through three formants; monster voices |
| `grunt` | the player's voice |
| `hall` | stereo reverb folded to mono |

Sounds that repeat often have several takes, picked at random.

| Takes | Effects |
|---|---|
| 5 | Riveter, Hit, Step |
| 3 | Boiler, Ricochet, Gib, PlatingHit, HealthHit, Explosion, Pain, Die |
| 2 | Sight, Windup, Drip |
| 1 | the rest |

Every play also varies pitch by up to 5%.

## Monster voices

| Kind | Base pitch (Hz) | Character |
|---|---|---|
| Gnasher | 190 | high, breathy snarl |
| Retcher | 118 | low formants, heavy gurgle |
| Warden | 96 | dry and flat; windup adds a charging whine |
| Hulk | 56 | very deep, long |

Each has four cries: Sight, Windup, Pain and Die.

## Effects and their triggers

| Effect | Trigger |
|---|---|
| Riveter, Boiler, Lance | shot |
| Ricochet | shot hits a surface (30% / 15% / 100% by weapon) |
| Teleport | enemy spawned |
| Sight | 60% of spawns, delayed 0.25..0.65 s; also idle growls from nearby monsters |
| Hit | enemy hit |
| Pain | hit that causes a flinch |
| Kill, Die, Gib | enemy killed (Gib only when gibbed) |
| Windup | attack windup |
| Bite, Spit, Cannon, Slash, Slam | attack executes (Cannon covers bolt and barrage) |
| PlatingHit, HealthHit | damage taken |
| RegenStart, Chime | plating regeneration starts and completes |
| Heal, Burst | healing, and burst healing |
| Chain | kill chain; pitch rises with its length |
| Overdrive | overdrive starts |
| Swing, Bash | melee miss or hit |
| Throw, Bounce, Explosion | grenade and barrels |
| Shove | barrel shoved |
| Alarm | sector starts |
| Clear, Gate | sector cleared, gate opened |
| Jump, Land, Slide | movement (Land volume follows fall speed) |
| Click | weapon switch and menu clicks |
| Hover | menu hover |
| Death | player died |
| Impact | game over screen |
| Groan, Clunk, Rise, Alarm, Hiss, Chime, Breath, Slam | [intro](ui-and-hud.md#intro) cues |

## World sounds

| Sound | Rule |
|---|---|
| Footsteps | every 2.3 units walked on the ground |
| Heartbeat | below 35 health; faster as health falls |
| Ambience | a drip, groan, hiss or clunk every 2.5..8.5 s, placed 5..14 units away |
| Idle growl | every 1.2..3.8 s, a random living monster within 24 units |

## Placement and mixing

| Rule | Value |
|---|---|
| Distance gain | 1 / (1 + (distance / 11)^1.6) |
| Pan | up to 0.75 left or right of the view |
| Voices | 32; the oldest is dropped |
| Duplicates | one start per effect per frame |
| Limiter | linear to 0.7, then soft up to 0.99 |

Player and interface sounds are not positioned.

The mixer is one custom audio source that runs for the whole session. The game
pushes commands (play, score, volume) into an inbox that the audio thread reads
with `try_lock` every 128 frames, so it never blocks.

## Volume

| Slider | Affects |
|---|---|
| Master | everything |
| SFX / Combat | effects |
| Music | the soundtrack (saved as `ambient` in settings) |
| Mute | everything |

## Listening without playing

`cargo run --release -- --render-audio <dir>` writes every effect to `sfx/`, a
tour of the music to `music.wav` and a scripted fight to `fight.wav`, without
opening an audio device.

## Adding a sound

1. Add a variant to `Sfx`, list it in `Sfx::all`, and give it takes if it repeats.
2. Write its recipe in `render` with a peak level and reverb.
3. Map an event to it in `from_events` in `audio.rs`.

A test checks every effect is audible and within range.
