//! Weapons lying in the world, to be swapped for one in hand.

use bevy::prelude::*;

use crate::{
    events::SimEvent,
    input::PlayerInput,
    player::Player,
    weapons::{Gun, SLOTS},
};

/// Distance at which a weapon can be picked up.
pub const REACH: f32 = 2.2;

/// A weapon on the ground.
#[derive(Component, Clone, Copy, Debug)]
pub struct Pickup {
    pub gun: Gun,
    pub pos: Vec3,
}

/// The slot a found weapon would go to: an empty one, else the one in hand.
/// The pistol's slot is never given up.
pub fn slot_for(player: &Player) -> usize {
    let arsenal = &player.arsenal;
    (1..SLOTS)
        .find(|&slot| arsenal.guns[slot].is_none())
        .unwrap_or_else(|| arsenal.current.max(1))
}

/// The nearest weapon within reach.
pub fn in_reach<'a>(
    player: Vec3,
    pickups: impl Iterator<Item = (Entity, &'a Pickup)>,
) -> Option<(Entity, Gun)> {
    pickups
        .map(|(e, p)| (e, p.gun, p.pos.distance(player)))
        .filter(|&(_, _, distance)| distance < REACH)
        .min_by(|a, b| a.2.total_cmp(&b.2))
        .map(|(e, gun, _)| (e, gun))
}

/// Swaps the weapon in reach for the one it displaces.
pub fn take(
    mut commands: Commands,
    input: Res<PlayerInput>,
    mut player: ResMut<Player>,
    mut pickups: Query<(Entity, &mut Pickup)>,
    mut events: MessageWriter<SimEvent>,
) {
    if !input.pressed(|b| b.interact) {
        return;
    }
    let found = in_reach(player.pos, pickups.iter());
    let Some((entity, gun)) = found else {
        return;
    };
    let slot = slot_for(&player);
    let old = player.arsenal.guns[slot].replace(gun);
    player.arsenal.current = slot;
    player.arsenal.cooldowns[slot] = 0.3;
    player.arsenal.secondary[slot] = 0.0;
    player.arsenal.queued = 0;
    match old {
        Some(old) => {
            if let Ok((_, mut pickup)) = pickups.get_mut(entity) {
                pickup.gun = old;
            }
        }
        None => commands.entity(entity).despawn(),
    }
    events.write(SimEvent::PickedUp);
}
