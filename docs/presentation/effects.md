# Effects and feedback

Particles, decals, lights and camera response. Code: `render/fx.rs` and the
telegraph parts of `render/actors.rs`. Every effect is triggered by a
[simulation event](../engineering/simulation-events.md).

## Particles

Camera-facing single-colour squares that step through a colour ramp over their
life. At most 4000 are alive; they stop on the floor.

| Ramp | Used for |
|---|---|
| Blood | hits, deaths, flying gibs |
| Bile | spit trail |
| Spark | impacts, ricochets, explosions |
| Fire | explosions, sulfur hazards |
| Smoke | explosions, grenade trail |
| Dust | impacts, landings, shockwaves, vents |
| Teleport | monster spawns |
| Flame | torches, muzzle |
| Tracer | Riveter shot |
| Beam | Lance shot |
| Slag | sparks from molten pools |

## Decals

| Mark | Left by |
|---|---|
| Hole | a shot hitting a surface (larger for the Lance) |
| Splat | blood thrown behind a hit, gib landings |
| Scorch | explosions near the floor |
| Pool | under every kill |

The newest 240 are kept and they are cleared on a new sector.

## By event

| Event | Visuals | Camera and screen |
|---|---|---|
| Shot | muzzle light and flame; tracer (Riveter) or beam (Lance) | punch, shake and muzzle light by the weapon's weight |
| Shot hits a surface | sparks, dust, bullet hole | |
| Enemy hit | blood sized by damage, splat on the surface behind | hit marker |
| Enemy killed | blood burst (tripled when gibbed), floor pool, extra splats when gibbed | kill marker, hit stop |
| Explosion | 260 fire, 90 spark and 60 smoke particles, a 15-unit light, scorch | shake falling off over 18 units |
| Enemy spawned | blue spiral and light | |
| Shockwave | ring of dust | shake falling off over 22 units |
| Bolt, barrage, spit fired | muzzle light on the monster | |
| Grenade bounce, barrel shoved | sparks | |
| Melee | | small punch; shake and hit stop on contact |
| Landed | dust | dip scaled by fall speed |
| Hurt | | view kicks away from the source, shake |
| Health / plating hit | | red wash (stronger for health) |
| Heal burst | | gold wash |
| Player died | | heavy red wash |

## Hit stop

The game clock slows to 8% for a moment, measured in real time.

| Kill or hit | Seconds |
|---|---|
| Fodder | 0 (0.04 when gibbed) |
| Duelist | 0.07 (0.11 when gibbed) |
| Anchor | 0.14 (0.18 when gibbed) |
| Melee contact | 0.05 |

## Camera feel

| Part | Source |
|---|---|
| Punch | recoil and melee, pitches the view up |
| Kick | direction of incoming damage |
| Shake | the square of accumulated trauma, which drains at 1.8 per second |
| Stride bob and landing dip | ground speed and fall speed |
| Strafe roll | sideways velocity, about 2 degrees at most |

## Telegraphs, hazards and projectiles

| Thing | Warning or look |
|---|---|
| Shockwave windup | copper ring of the reach it will cover |
| Barrage windup | sulfur ring on the player that tightens |
| Bolt windup | sighting line that thickens until release |
| Hazard | outline while arming, filled disc once it hurts; fire (sulfur) or dust (vent) rising |
| Shockwave wave | expanding copper band throwing dust |
| Bolt and spit | spinning model with a spark or bile trail |
| Grenade | tumbling with a smoke trail |
| Shoved barrel | spins and throws sparks |

## Ambient

Torches shed flame particles, slag pools spit sparks and flash now and then, and
dust hangs in the air (see [rendering](rendering.md#level-geometry)).

## Adding an effect

Add the event in the simulation, then handle it in `react` in `render/fx.rs` and,
if it should be heard, in [sound](sound-effects.md). See
[adding content](../engineering/adding-content.md).

## Weight

`heft.rs` puts every weapon in one of four classes. The class sets the view
punch, the throw of the weapon in the hand, the muzzle light and the low thump
under its report.

| Class | Weapons | Punch (rad) |
|---|---|---|
| Light | Riveter, Spiker, Furnace Hose, Arc Coil | 0.018 |
| Medium | Stub, Ripsaw, Limpet, Choir, Lodestone | 0.038 |
| Heavy | Boiler, Slag Mortar, Harpoon, Toll | 0.072 |
| Super | Lance, Ram, Crucible | 0.1 |
