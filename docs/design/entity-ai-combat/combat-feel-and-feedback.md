# Combat Feel and Feedback

What a hit, a kill and a wound should feel like. The built version is described
in [combat](../../game/combat.md) and [effects](../../presentation/effects.md).

## The chain of a hit

| Moment | Feedback |
|---|---|
| Trigger | flash, recoil, view punch, report |
| Flight or ray | tracer or bolt where it helps reading |
| Impact | blood or sparks, a hit sound, a marker |
| Reaction | flinch, stagger or nothing, by the size of the monster |
| Kill | death voice, fall or gib, stain that stays, heal |

If one link is missing the hit feels dry.

## Scale

Feedback grows with what happened: a chip on a Hulk is small, a gibbed pack is
loud. When everything is at full strength, nothing stands out.

## Momentum

Killing quickly is rewarded with a chain count and a short overdrive. It exists
to pull the player forward, and it must never be needed to survive.

## Damage to the player

- The player always knows the direction.
- Plating and flesh sound different.
- Low health is felt (heartbeat, face) without hiding the screen.

## Limits

- Never remove control for more than a flinch.
- Shake and flashes stay short and do not cover a wind-up.

## Ideas not yet built

- Wounds painted onto skins as health drops.
- A slow-motion beat on the last kill of a sector. (Heavy kills already freeze
  the world for an instant.)

## As Built

The chain count and overdrive under Momentum are not in the game. A kill gives a
brief burst of speed instead. Limbs come off where shots land, and losing legs
slows a monster.
