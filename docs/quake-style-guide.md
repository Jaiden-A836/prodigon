# Quake 1 Style Guide

The standing art, animation, combat-feel and audio direction for Prodigon. Read
this before adding or changing anything the player sees or hears. Quake (1996) is
the reference for the feel; where this guide and
[designs-and-ideas](designs-and-ideas/README.md) disagree, this guide wins.

## Rules

- Everything is original. Never copy id Software's models, textures, sounds,
  music, names or code. Match the technique and the mood, not the assets.
- Low resolution and crisp: nearest-neighbour filtering, no smoothing, no bloom,
  no PBR, no soft gradients.
- Grim, not cartoon: rust, rot, stone and meat. No neon, no clean sci-fi.
- Readability beats atmosphere: an attack wind-up must be visible and audible.

## Palette

- Browns, olive, rust, grey-blue iron and muted flesh, shaded in stepped ramps.
- Fullbright accents only for danger and power: sulfur yellow, furnace orange,
  blood red. Everything else takes the level's light.

## Textures

- 64 px for surfaces, 128 px for skins. Hand-painted look: blotchy noise, pixel
  grain, shadow in creases, highlight on edges.
- Level: riveted plate, grime-streaked concrete, stone blocks, grating, hazard
  stripes, pipes, stencilled crates.
- Skins: muscle shading, scars, stitched seams, strapped-on rusted armour, blood.

## Lighting

- Mostly baked vertex light: dark corners, pools of light, strong contrast.
- Torches and tubes flicker on a 10 Hz pattern, one letter per step, `a` dark and
  `m` normal. Flicker `mmnmmommommnonmmonqnmmo`, slow pulse
  `abcdefghijklmnopqrstuvwxyzyxwvutsrqponmlkjihgfedcba`.
- Short dynamic lights for muzzle flashes (0.1 s) and explosions (0.5 s,
  shrinking). Liquids glow and warp with a sine on the texture coordinates.

## Monsters

- Low polygon (roughly 200 to 800 triangles), angular, with a readable
  silhouette at distance.
- Forward hunch, bent knees, long arms, oversized hands and weapons, small sunken
  heads. Never a plain box.
- Each one has its own silhouette, colour, voice and death.

| Monster | Role | Silhouette |
|---|---|---|
| Gnasher | melee fodder | lean, hunched flayed beast on long arms, pounces |
| Retcher | ranged fodder | bloated sac, thin legs, spits bile |
| Warden | duelist | tall masked armoured trooper with blade and gun arm |
| Hulk | anchor | huge pale brute, furnace in the chest, slab fists |

## Animation

- Poses step at 10 Hz with no blending, like Quake's vertex frames.
- Every monster has idle, walk (with an uneven, lurching stride), wind-up,
  attack, recovery, pain and at least two deaths.
- Corpses stay on the floor. Overkill and blasts gib: head and chunks thrown with
  spin, bouncing, leaving blood.

## Combat feel

- Pain interrupts small monsters; big ones only flinch after heavy damage.
- Every hit: blood spray along the shot, a hit sound, a short marker. Every kill:
  a distinct sound, a brief hit-stop on big ones, gore.
- Missed shots leave sparks, dust and a mark on the wall.
- View punch of about 2 degrees per shot (4 for the shotgun), recovering at
  10 degrees per second; damage kicks the view toward the source; strafing rolls
  it up to 2 degrees; a light head bob.
- Screen flashes: red when hurt, amber for pickups and power.
- Explosions: a burst of particles on a yellow to dark ramp, a shrinking light,
  shake that falls off with distance.

## Movement

- Fast. Walk near 8 m/s, strong air control, jumps that feel light, no stamina.

## HUD

- A chunky bottom status bar with big pixel digits for health, plating and
  weapon state, and a face that reacts to damage.
- One bitmap font, hard drop shadows, no rounded corners.

## Audio

- Gritty and close: a sharp transient, a body and a room tail on every effect,
  with several variants and pitch jitter. Nothing may sound like a bare beep.
- Each monster has sight, idle, pain, death and attack voices.
- Effects are positioned: quieter with distance and panned.
- Music is fully dynamic and never a constant drone. Stems (texture, percussion,
  bass, lead) share one tempo and key, enter on the bar as danger rises, fall
  away after about five seconds of calm, and leave real silence between phrases.
- Dark, industrial and ambient: machine noises, metal percussion, distortion.

## Reference numbers

From id's published source and public write-ups, to guide tuning only: monster
animations run 3 to 17 frames at 10 frames per second; muzzle lights last 0.1 s;
explosions throw about 1000 particles for half a second to a second; view roll
tops out at 2 degrees.
