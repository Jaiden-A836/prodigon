# Models and animation

Every model is built in code; there are no mesh files. Code: `render/model.rs`,
`monsters.rs`, `actors.rs`, `guns.rs`, `viewmodel.rs`. Gameplay behaviour is in
[monsters](../game/monsters.md).

## Model system

A `Model` is a set of points, each rigidly bound to one bone, and the quads that
join them.

| Primitive | Use |
|---|---|
| `tube` | A loft through cross sections; torsos, limbs, barrels |
| `glow_tube` | A tube that ignores lighting; eyes, sores, coils |
| `spike` | A four-sided cone; teeth, claws, horns |
| `block` | A box; hands, feet, plates |
| `card` | A flat picture showing a whole atlas cell; eyes, faceplates, muzzle flash |

Each primitive takes an atlas cell (`tile`) for its texture.

Posing is done on the CPU. The mesh is rebuilt only when the pose frame changes,
and vertex colours are recomputed at the same time: a key light from the upper
front, plus darkening toward the floor as a cheap contact shadow.

### Skeleton

All monsters share twelve bones.

```text
Hips ─┬─ Chest ─┬─ Head ── Jaw
      │         ├─ ArmL ── ForeL
      │         └─ ArmR ── ForeR
      ├─ LegL ── ShinL
      └─ LegR ── ShinR
```

A `Pose` is one rotation per bone plus an offset of the hips.

## The monsters

| Kind | Role | Height | Shape | Eye colour |
|---|---|---|---|---|
| Gnasher | melee fodder | about 1.1 | Galloping quadruped: long snout, dropping jaw, spine ridge, horns, tail | yellow |
| Retcher | ranged fodder | about 1.1 | Squat swollen belly with glowing sores, four eyes, thin arms | green |
| Warden | duelist | about 2.1 | Armoured soldier: helmet slit, power pack and vents, serrated left blade, right arm cannon | red |
| Hulk | anchor | about 2.6 | Huge torso with a furnace grate, smoke stacks, small sunken head, tusks, great fists | orange |

Each kind has its own skin atlas with painted muscle fibre, veins, scars, riveted
plate, rust and dried blood.

## Animation

Monster animation steps at 10 frames per second on purpose, as the style guide
asks.

| State | Chosen when | What it looks like |
|---|---|---|
| Strike | the attack is executing | a held attack pose per kind and attack |
| Recover | after an attack | slumped and heaving, open to punishment |
| Pain | flinching | recoil that jerks side to side |
| Windup | winding up an attack | a telling pose that trembles harder toward release |
| Walk | moving faster than 0.6 | eight-frame cycle paced by ground speed |
| Idle | otherwise | breathing and an occasional glance, offset per monster |

The first matching row wins.

### Attack tells

| Kind and attack | Windup | Strike |
|---|---|---|
| Gnasher bite | crouches, jaw opens | pounces, forelegs out |
| Retcher spit | rears back, jaw drops | heaves forward |
| Warden lunge | coils, blade drawn back | deep step with a cross-body slash |
| Warden bolt | levels the cannon, braces | recoil |
| Hulk shockwave | both fists overhead | slams down |
| Hulk barrage | rears back and roars | arms thrown wide and forward |

Ground [telegraphs](effects.md#telegraphs-hazards-and-projectiles) go with these.

### Hit, death and gore

| Event | Result |
|---|---|
| Hit | the body flashes warm for 0.09 s; pain pose if it flinches |
| Death | 8-frame fall with a small bounce; the variant depends on where the blow came from |
| Gib | the body vanishes and ten pieces fly: head, two forearms, seven meat chunks |

| Blow direction | Fall |
|---|---|
| from the front | onto its back |
| from behind | onto its face |
| from the side | spins onto its side |

Corpses slide with the killing blow, darken, and stay; the oldest go once there
are more than 18. Gibs tumble with gravity, bounce off walls, stain the floor on
hard landings, trail blood while fast, and last 25 s (70 at most). A new arena
clears both.

## Props and projectiles

| Object | Model |
|---|---|
| Warden and Hulk bolt | three crossed glowing spikes, spinning |
| Retcher spit | glowing teardrop |
| Grenade | banded drum with a glowing seam |
| Barrel | banded drum with a glowing cap |
| Meat chunk | lumpy tube with a bone sticking out |

## Weapons and arms

Each weapon is a fixed body, one moving part, and a muzzle point, sharing one
atlas. Both arms are part of the model.

| Weapon | Body | Moving part and motion |
|---|---|---|
| 1 Riveter | steel receiver, under-barrel, hazard magazine | barrel assembly, short 0.1 s stroke |
| 2 Boiler | brass boiler, twin barrels, pressure gauge | pump with the left hand, racks 0.3 to 0.68 s after firing |
| 3 Lance | twin prongs around a glowing rod, sight | brass coils, slow 0.9 s stroke |

### Viewmodel motion

| Motion | Trigger | Behaviour |
|---|---|---|
| Recoil | firing | kick of 0.65 to 3.4 by [weight](effects.md#weight), settling fast |
| Muzzle flash | firing | 0.07 s, random roll and size |
| Raise | weapon switch | rises from below |
| Bash | melee | thrusts forward and across |
| Dip | landing or grenade throw | drops and recovers |
| Bob | walking | side and down sway scaled by speed |
| Breath | always | slight vertical drift |
| Lag | turning | trails behind quick looks |
| Roll | sliding | tilts |

The weapon is hidden while zoomed and after death.

## People

`render/vanguards.rs` builds the garrison and survivors on the same skeleton as
the monsters: armour or a coat over a jointed body, a painted face in one of
four looks, hair or an open helm. Duties (stand, walk, spar, shoot, sit) are
poses stepped ten times a second.
