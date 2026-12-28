# Models and animation

Every model is built in code; there are no mesh files. Code: `render/model.rs`,
`monsters.rs` and `monsters/`, `actors.rs`, `guns.rs` and `guns/`,
`viewmodel.rs`, `vanguards.rs`, `props.rs`. Gameplay behaviour is in
[monsters](../game/monsters/README.md).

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

## Monsters

There are 51 species. Apart from the Nest and the Keystone, which have bodies of
their own, each is built on one of four rigs, then dressed with its own parts,
scale, skin and voice pitch (`monsters/species.rs`). Elite traits add marks to
the body.

| Rig | Base height | Shape | Eye colour |
|---|---|---|---|
| Gnasher | about 1.1 | galloping quadruped: long snout, dropping jaw, spine ridge, horns, tail | yellow |
| Retcher | about 1.1 | squat swollen belly with glowing sores, four eyes, thin arms | green |
| Warden | about 2.1 | armoured soldier: helmet slit, power pack and vents, serrated left blade, right arm cannon | red |
| Hulk | about 2.6 | huge torso with a furnace grate, smoke stacks, small sunken head, tusks, great fists | orange |

## Animation

Monster animation steps at 10 frames per second on purpose, as the style guide
asks.

| State | Chosen when (first match) | What it looks like |
|---|---|---|
| Strike | the attack is executing | a held attack pose per rig and attack |
| Recover | after an attack | slumped and heaving, open to punishment |
| Pain | flinching | recoil that jerks side to side |
| Windup | winding up an attack | a telling pose that trembles harder toward release |
| Walk | moving faster than 0.6 | eight-frame cycle paced by ground speed |
| Idle | otherwise | breathing and an occasional glance, offset per monster |

A sleeper is slumped, a perched monster hangs upside down from the ceiling, and
one that lost a leg sinks and leans.

### Attack tells of the base four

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
| Limb lost | the part leaves the body and flies off |
| Death | 8-frame fall with a small bounce; the variant depends on where the blow came from |
| Gib | the body vanishes and ten pieces fly: head, two forearms, seven meat chunks |

| Blow direction | Fall |
|---|---|
| from the front | onto its back |
| from behind | onto its face |
| from the side | spins onto its side |

Corpses slide with the killing blow, darken and stay; the oldest go once there
are more than 18. A corpse can itself be gibbed. Gibs tumble with gravity,
bounce off walls, stain the floor on hard landings, trail blood while fast, last
25 s and are capped at 70. A new sector or extraction clears them.

## Props and projectiles

| Object | Model |
|---|---|
| Monster bolt | three crossed glowing spikes, spinning |
| Spit and glob | glowing teardrop |
| Grenade | banded drum with a glowing seam |
| Meat chunk | lumpy tube with a bone sticking out |

`render/props.rs` shapes the 15 room props: barrel, crates, gas bottle, steam
pipe, coolant, fuse box, crucible, rack, crusher, jump plate, turret, locker,
cache, corpses and spikes. The crusher rises slowly and drops at once; an armed
turret spins.

## Weapons and arms

Each of the 31 weapon frames is a fixed body, one moving part and a muzzle point,
sharing one atlas; the hands are part of the model, and match the
Vanguards' as the [style guide](../quake-style-guide.md#the-players-hands) sets
out. Riveter, Boiler and Lance are
in `render/guns.rs`, the rest in `guns/frames.rs` and `guns/arsenal.rs`, which
also holds the melee weapons. The armory wall shows stored weapons 1.7 times
larger (`render/arms.rs`).

The moving part strokes after each shot:

| Weapons | Travel | Time after firing (s) |
|---|---|---|
| Riveter, Spiker | 0.07 | 0..0.1 |
| Boiler | 0.13 | 0.3..0.68 (pumped) |
| Lance | 0.09 | 0..0.9 |
| Stub | 0.05 | 0..0.2 |
| Piston Ram | 0.22, forward | 0..0.35 |
| Harpoon | 0.2 | 0..0.8 |
| Toll | 0.06 | 0..0.5 |
| Slag Mortar, Limpet, Choir | 0.06 | 0..0.4 |
| Ripsaw, Lodestone, Crucible | 0.1 | 0..0.6 |
| Arc Coil, Furnace Hose | 0.02 | 0..0.1 |
| Twinspit, Ticket Punch, Flare Pistol | 0.05 | 0..0.16 |
| Thresher, Steam Drill, Frost Bellows, Split Prism | 0.03 | 0..0.1 |
| Coachlock, Arbalest | 0.14 | 0.4..1.1 |
| Doorknocker, Shrapnel Fan, Gib Hopper | 0.12 | 0.15..0.5 |
| Longnail, Stovepipe, Anvil | 0.08 | 0..0.8 |

### Viewmodel motion

| Motion | Trigger | Behaviour |
|---|---|---|
| Recoil | firing | kick of 0.65 to 3.4 by [weight](effects.md#weight), settling fast; heavy ones twist |
| Muzzle flash | firing | 0.07 s, random roll and size |
| Raise | weapon switch | rises from below |
| Bash | melee | thrusts forward and across while the melee weapon chops |
| Dip | landing or grenade throw | drops and recovers |
| Bob | walking | side and down sway scaled by speed |
| Breath | always | slight vertical drift |
| Lag | turning | trails behind quick looks |
| Roll | sliding | tilts |
| Draw | weapon switch | swings up into the hands |
| Parts | firing | drills and saws spin, drums index, breeches break open |
| Blows | melee | chop, backhand and thrust in turn |
| Carriage | running, jumping, strafing | sways, lifts and leans with the body |
| Fidget | 5 s idle | one of three handling moves |

Idle monsters also look about, roar or shake themselves now and then. Monsters
out of view hold their last pose.

The weapon is hidden while zoomed and after death.

## People

`render/vanguards.rs` builds the garrison and survivors on the same skeleton as
the monsters: armour or a coat over a jointed body, a painted face in one of four
looks, hair or an open helm. Duties are poses stepped ten times a second.
