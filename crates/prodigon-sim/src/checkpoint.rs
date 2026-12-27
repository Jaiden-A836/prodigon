//! Where an area was left, so that quitting inside one can be picked up again
//! from the last checkpoint.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    Stats,
    arena::Arena,
    enemy::Enemy,
    mission::{FightState, Mission, Objective},
    player::Player,
};

/// An area as it stood at its last checkpoint.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Checkpoint {
    /// Which mission on the table it was.
    pub offer: usize,
    stage: usize,
    cleared: Vec<usize>,
    lit: Vec<usize>,
    key_taken: bool,
    at: [f32; 3],
    recall: bool,
    iron: u32,
    /// For each optional job, how far it got and what is still lying about.
    sides: Vec<(u32, Vec<[f32; 3]>)>,
    surprised: bool,
}

impl Checkpoint {
    /// Notes down the running mission, if there is one.
    pub fn take(world: &World, offer: usize) -> Option<Self> {
        let mission = world.get_resource::<Mission>()?;
        let player = world.resource::<Player>();
        let arena = world.resource::<Arena>();
        let done = |i: &usize| mission.encounters[*i].state == FightState::Done;
        Some(Self {
            offer,
            stage: mission.stage,
            cleared: (0..mission.encounters.len()).filter(done).collect(),
            lit: (0..mission.generators.len())
                .filter(|&i| mission.generators[i].lit)
                .collect(),
            key_taken: arena.key_room.is_some() && mission.key.is_none(),
            at: player.pos.to_array(),
            recall: player.recall.is_some(),
            iron: world.resource::<Stats>().iron,
            sides: mission
                .sides
                .iter()
                .map(|s| (s.got, s.spots.iter().map(|p| p.to_array()).collect()))
                .collect(),
            surprised: mission.surprise.is_some_and(|s| s.done),
        })
    }

    /// Brings a freshly started mission forward to where this one was left.
    pub fn apply(&self, world: &mut World) {
        let at = Vec3::from_array(self.at);
        {
            let mut mission = world.resource_mut::<Mission>();
            let stage = self.stage.min(mission.plan.len() - 1);
            if mission.plan[..stage].contains(&Objective::Retrieve) {
                mission.core = None;
            }
            mission.stage = stage;
            mission.config.objective = mission.plan[stage];
            for &i in &self.cleared {
                if let Some(encounter) = mission.encounters.get_mut(i) {
                    encounter.state = FightState::Done;
                    encounter.waves.clear();
                }
            }
            for &i in &self.lit {
                if let Some(generator) = mission.generators.get_mut(i) {
                    generator.lit = true;
                }
            }
            if self.key_taken {
                mission.key = None;
            }
            mission.banked = self.iron;
            if let Some(surprise) = &mut mission.surprise {
                surprise.done = self.surprised;
            }
            for (side, (got, spots)) in mission.sides.iter_mut().zip(&self.sides) {
                side.got = *got;
                side.spots = spots.iter().map(|&p| Vec3::from_array(p)).collect();
            }
        }
        if self.key_taken {
            for door in &mut world.resource_mut::<Arena>().doors {
                door.keyed = false;
                door.locked = false;
            }
        }
        let beaten: Vec<Entity> = world
            .query::<(Entity, &Enemy)>()
            .iter(world)
            .filter(|(_, e)| self.cleared.contains(&e.gate))
            .map(|(entity, _)| entity)
            .collect();
        for entity in beaten {
            world.despawn(entity);
        }
        world.resource_mut::<Stats>().iron = self.iron;
        let mut player = world.resource_mut::<Player>();
        player.pos = at;
        player.recall = self.recall.then_some(at);
    }
}
