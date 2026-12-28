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

Every weapon has its own report, with a low thump sized by its
[weight](effects.md#weight). Sounds that repeat often have several takes, picked
at random.

| Takes | Effects |
|---|---|
| 5 | Riveter, Furnace Hose and Arc Coil reports, Hit, Step |
| 3 | other weapon reports, Ricochet, Gib, PlatingHit, HealthHit, Explosion, Pain, Die |
| 2 | Sight, Windup, Drip |
| 1 | the rest |

Every cue also varies pitch by up to 5%.

## Monster voices

Four voices, one per body rig, each with Sight, Windup, Pain and Die cries. Many
species shift the pitch up or down.

| Voice | Base pitch (Hz) | Character |
|---|---|---|
| Gnasher | 190 | high, breathy snarl |
| Retcher | 118 | low formants, heavy gurgle |
| Warden | 96 | dry and flat; windup adds a charging whine |
| Hulk | 56 | very deep, long |

## Effects and their triggers

| Effect | Trigger |
|---|---|
| Weapon report | firing |
| Ricochet | shot hits a surface (15% Boiler, 100% Lance, 30% others); lightning arc (25%) |
| Teleport | enemy spawned or raised |
| Sight | 60% of spawns, delayed 0.25..0.65 s; idle growls |
| Hit | enemy hit |
| Pain | hit that causes a flinch |
| Kill, Die, Gib | enemy killed (Gib only when gibbed) |
| Gib | also a corpse gibbed, a limb lost, a slam into something |
| Windup | attack windup |
| PlatingHit, HealthHit | damage taken |
| RegenStart | plating regeneration starts |
| Chime | regeneration complete, objective step, stage cleared, side work, key, iron, arrival |
| Heal, Burst | healing, burst healing |
| Swing, Bash | melee miss or hit |
| Throw, Bounce, Explosion | grenade and blasts |
| Shove | barrel shoved, hooked, ridden |
| Door | a door moves |
| Clunk | door stopped, room cleared, prop worked, station used |
| Gate | room sealed, arena gate opened, jump pad, recall, key |
| Alarm | sector start; room sealed and objective complete (not under the Silence mutator) |
| Clear | sector cleared, objective complete, gate entered, extraction |
| Jump, Land, Slide, Splash | movement (Land volume follows fall speed) |
| Click | weapon switch, iron found, spoken lines, menu clicks |
| Hover | menu hover |
| Death | player died |
| Impact | game over screen |

[Intro](intro.md#sound) cues also use Drip, Groan, Hiss, Rise and Breath.

A weapon reaction plays the Frost Bellows report. Grenades that burst use a
weapon report (Toll for the bell, Frost Bellows for cold and ward, Arc Coil for
web and blink, Slag Mortar for the slag pot) or Explosion.

### Monster attacks

| Sound | Attacks |
|---|---|
| Bite | bite |
| Spit | spit, glob |
| Cannon | bolt, barrage, volley, spiral, sweep |
| Lance report | snipe |
| Slash | lunge, hook |
| Slam | shockwave, slam, charge, leap |
| Explosion | rain, flood, burst |
| Rise | summon, raise |
| Gib | hatch |

## World sounds

| Sound | Rule |
|---|---|
| Footsteps | every 2.3 units walked on the ground |
| Heartbeat | below 35 health; faster as health falls |
| Ambience | a drip, groan, hiss or clunk every 2.5..8.5 s, placed 5..14 units away; silent while paused |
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
| Music | the soundtrack |
| Mute | everything |

## Listening without playing

`cargo run --release -- --render-audio <dir>` writes every effect to `sfx/`, the
[music](music.md#hearing-and-testing-it) and a scripted fight to `fight.wav`,
without opening an audio device.

## Adding a sound

1. Add a variant to `Sfx`, list it in `Sfx::all`, and give it takes if it repeats.
2. Write its recipe in `render` with a peak level and reverb.
3. Map an event to it in `from_events` in `audio.rs`.

A test checks every effect is audible and within range.
