//! Thrown monsters hurt themselves on walls and on each other, and whatever
//! the room has finished off is laid to rest.

use bevy::prelude::*;

use crate::{
    Stats,
    arena::Arena,
    enemy::{self, Body, Enemy, Hit, Spoils},
    events::SimEvent,
    physics::collides,
    player::Player,
};

/// Knockback speed at which hitting something starts to hurt.
const SLAM: f32 = 5.0;
/// Damage for every metre a second over that, into a wall.
const WALL: f32 = 6.0;

/// Finds monsters flung into something and makes both sides feel it.
pub fn run(
    mut commands: Commands,
    arena: Res<Arena>,
    mut player: ResMut<Player>,
    mut stats: ResMut<Stats>,
    mut events: MessageWriter<SimEvent>,
    mut enemies: Query<(Entity, &mut Enemy, &mut Body)>,
) {
    let flung: Vec<(Entity, Vec3, f32)> = enemies
        .iter()
        .filter(|(_, e, _)| !e.dead && e.knock.length() > SLAM)
        .map(|(entity, e, b)| (entity, e.knock, b.radius))
        .collect();
    let mut blows: Vec<(Entity, f32, Vec3)> = Vec::new();
    for (entity, knock, radius) in flung {
        let Ok((_, _, body)) = enemies.get(entity) else {
            continue;
        };
        let (at, height, centre) = (body.pos, body.height, body.center());
        let speed = knock.length();
        let way = knock / speed;
        // Low ledges are stepped over, not slammed into.
        let ahead = at + way * 0.3 + Vec3::Y * 0.6;
        let wall = collides(&arena, ahead, radius, (height - 0.6).max(0.2));
        let struck = enemies
            .iter()
            .find(|(other, e, b)| {
                let apart = (b.center() - centre).with_y(0.0);
                *other != entity
                    && !e.dead
                    && apart.length() < radius + b.radius + 0.2
                    && apart.dot(way) > 0.0
            })
            .map(|(other, ..)| other);
        if !wall && struck.is_none() {
            continue;
        }
        let amount = (speed - SLAM) * WALL + 5.0;
        blows.push((entity, amount, way));
        let mut passed = Vec3::ZERO;
        if let Ok((_, mut thrown, _)) = enemies.get_mut(entity) {
            if struck.is_some() {
                passed = thrown.knock * 0.6;
            }
            // Spent, so that one slam is only counted once.
            thrown.knock = Vec3::ZERO;
        }
        if let Some(other) = struck
            && let Ok((_, mut hit, _)) = enemies.get_mut(other)
        {
            hit.knock += passed;
            hit.maul(entity, 0.0);
            blows.push((other, amount * 0.6, way));
        }
        events.write(SimEvent::Slammed { pos: centre });
    }
    // Whatever a press or a bed of spikes has finished off falls here too.
    blows.extend(
        enemies
            .iter()
            .filter(|(_, e, _)| !e.dead && e.health <= 0.0)
            .map(|(entity, ..)| (entity, 0.0, Vec3::Y)),
    );
    for (entity, amount, dir) in blows {
        let Ok((_, mut enemy, body)) = enemies.get_mut(entity) else {
            continue;
        };
        // Struck over the top of the body, so no one limb takes it.
        let hit = Hit {
            amount,
            at: body.pos + Vec3::Y * body.height,
            dir,
            force: 0.0,
            explosive: false,
        };
        enemy::damage(
            &mut commands,
            entity,
            &mut enemy,
            &body,
            hit,
            Spoils {
                player: &mut player,
                stats: &mut stats,
                events: &mut events,
            },
        );
    }
}
