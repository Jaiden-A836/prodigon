//! What each kind of grenade does where it goes off.

use bevy::prelude::*;

use crate::{
    arena::Arena,
    enemy::{Body, Enemy, Hit},
    events::SimEvent,
    hazards::{Blast, Blasts, Bolt},
    physics::collides,
    player::Player,
    tuning::{DT, grenade, player as pt},
    weapons::{
        Gun, Nade,
        resolve::{Blows, Patch, PatchKind},
    },
};

/// A grenade that has just gone off.
#[derive(Message, Clone, Copy)]
pub struct Burst {
    pub kind: Nade,
    pub at: Vec3,
}

/// How far a grenade's own effect reaches.
pub fn reach(kind: Nade) -> f32 {
    match kind {
        Nade::Frag => grenade::RADIUS,
        Nade::Leech | Nade::Slag | Nade::Parasite => 5.0,
        Nade::Bell => 10.0,
        Nade::Ward => 3.2,
        _ => 8.0,
    }
}

/// Applies the grenades that went off this tick.
pub fn burst(
    mut commands: Commands,
    mut bursts: MessageReader<Burst>,
    arena: Res<Arena>,
    mut player: ResMut<Player>,
    mut enemies: Query<(Entity, &mut Enemy, &Body)>,
    mut blasts: ResMut<Blasts>,
    mut blows: ResMut<Blows>,
    mut events: MessageWriter<SimEvent>,
) {
    for &Burst { kind, at } in bursts.read() {
        if kind == Nade::Frag {
            blasts.0.push(Blast {
                at,
                radius: grenade::RADIUS,
                damage: grenade::DAMAGE,
                hurts: None,
            });
            continue;
        }
        events.write(SimEvent::Burst { kind, pos: at });
        let floor = at.with_y(arena.floor_at(at + Vec3::Y * 0.2));
        let near: Vec<(Entity, Vec3)> = enemies
            .iter()
            .filter(|(_, e, b)| {
                !e.dead
                    && b.center().distance(at) < reach(kind)
                    && arena.line_of_sight(at + Vec3::Y * 0.3, b.center())
            })
            .map(|(e, _, b)| (e, b.center()))
            .collect();
        let mut strike = |entity: Entity, point: Vec3, amount: f32, dir: Vec3, force: f32| {
            let hit = Hit {
                amount,
                at: point,
                dir: dir.normalize_or_zero(),
                force,
                explosive: true,
            };
            blows.spill(entity, hit, Gun::default());
        };
        match kind {
            Nade::Frag => {}
            Nade::Slag => {
                commands.spawn(Patch {
                    pos: floor,
                    radius: 3.2,
                    life: 7.0,
                    damage: 45.0,
                    kind: PatchKind::Slag,
                    gun: Gun::default(),
                    tick: 0.0,
                });
            }
            Nade::Ward => {
                commands.spawn(Patch {
                    pos: floor,
                    radius: reach(kind),
                    life: 8.0,
                    damage: 0.0,
                    kind: PatchKind::Ward,
                    gun: Gun::default(),
                    tick: 0.0,
                });
            }
            Nade::Blink => {
                if !collides(&arena, floor + Vec3::Y * 0.05, pt::RADIUS, player.height) {
                    player.pos = floor;
                    player.previous_pos = floor;
                    player.velocity = Vec3::ZERO;
                }
            }
            Nade::Cold | Nade::Web | Nade::Tar | Nade::Bell => {
                for &(entity, point) in &near {
                    let Ok((_, mut foe, _)) = enemies.get_mut(entity) else {
                        continue;
                    };
                    let boss = foe.species.is_boss();
                    match kind {
                        Nade::Cold if !boss => {
                            foe.slow = 5.0;
                            foe.flinch = foe.flinch.max(2.2);
                        }
                        Nade::Web => {
                            if !boss {
                                foe.flinch = foe.flinch.max(1.6);
                            }
                            events.write(SimEvent::Arc {
                                from: at + Vec3::Y,
                                to: point,
                            });
                            strike(entity, point, 55.0, Vec3::Y, 2.0);
                        }
                        Nade::Tar => {
                            foe.slow = 8.0;
                            foe.weak = 8.0;
                        }
                        Nade::Bell => {
                            foe.stagger();
                            strike(entity, point, 15.0, point - at, 16.0);
                        }
                        _ => {}
                    }
                }
            }
            Nade::Vacuum => {
                for &(entity, point) in &near {
                    let pull = at - point;
                    strike(entity, point, 30.0, pull, (pull.length() * 4.0).min(24.0));
                }
            }
            Nade::Leech => {
                for &(entity, point) in &near {
                    strike(entity, point, 60.0, point - at, 4.0);
                }
                let gain = 6.0 * near.len().min(10) as f32;
                player.vitals.health = (player.vitals.health + gain).min(100.0);
            }
            Nade::Madness => {
                // Each goes for whichever of the others stands nearest.
                for &(entity, point) in &near {
                    let other = near
                        .iter()
                        .filter(|(e, _)| *e != entity)
                        .min_by(|a, b| {
                            a.1.distance_squared(point)
                                .total_cmp(&b.1.distance_squared(point))
                        })
                        .map(|&(e, _)| e);
                    if let (Some(other), Ok((_, mut foe, _))) = (other, enemies.get_mut(entity)) {
                        foe.maul(other, 0.0);
                    }
                }
            }
            Nade::Parasite => {
                let mut sorted = near.clone();
                sorted.sort_by(|a, b| {
                    a.1.distance_squared(at)
                        .total_cmp(&b.1.distance_squared(at))
                });
                if let [(host, _), (prey, _), ..] = sorted[..] {
                    if let Ok((_, mut foe, _)) = enemies.get_mut(host) {
                        foe.maul(prey, 0.0);
                        foe.grudge = Some((prey, 30.0));
                    }
                    // The rest come for the traitor.
                    for &(other, _) in &sorted[1..] {
                        if let Ok((_, mut foe, _)) = enemies.get_mut(other) {
                            foe.maul(host, 0.0);
                        }
                    }
                }
            }
        }
    }
}

/// Swallows enemy shots that reach a standing ward.
pub fn wards(mut commands: Commands, patches: Query<&Patch>, bolts: Query<(Entity, &Bolt)>) {
    for patch in patches.iter().filter(|p| p.kind == PatchKind::Ward) {
        for (entity, bolt) in &bolts {
            let next = bolt.pos + bolt.velocity * DT;
            if next.distance(patch.pos + Vec3::Y) < patch.radius {
                commands.entity(entity).despawn();
            }
        }
    }
}
