//! Where an area was left, so that quitting inside one can be picked up again
//! from the last checkpoint.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    Stats,
    arena::Arena,
    director::Director,
    enemy::{Body, Enemy},
    gear::Shrine,
    mission::{FightState, Mission, Objective, Quarry},
    nav::NavField,
    player::Player,
    props::{Prop, PropKind},
};

/// An area as it stood at its last checkpoint.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Checkpoint {
    /// Which mission on the table it was.
    pub offer: usize,
    stage: usize,
    /// Steps already paid for, and whether the last one is done.
    paid: usize,
    complete: bool,
    cleared: Vec<usize>,
    lit: Vec<usize>,
    key_taken: bool,
    at: [f32; 3],
    recall: bool,
    iron: u32,
    /// For each optional job, how far it got and what is still lying about.
    sides: Vec<(u32, Vec<[f32; 3]>)>,
    surprised: bool,
    /// Time already spent in the area.
    seconds: f32,
    /// The hunted monster: whether it is down, how often it has broken away
    /// and the encounter it is in.
    quarry: Option<(bool, u32, usize)>,
    /// Where the props that are gone first stood.
    spent: Vec<[f32; 3]>,
    /// Lockers already emptied.
    opened: Vec<[f32; 3]>,
    /// Relics not yet taken up.
    shrines: Option<Vec<[f32; 3]>>,
}

/// Whether a saved spot is this one.
fn same(saved: [f32; 3], at: Vec3) -> bool {
    Vec3::from_array(saved).distance_squared(at) < 1e-4
}

impl Checkpoint {
    /// Notes down the running mission, if there is one.
    pub fn take(world: &World, offer: usize) -> Option<Self> {
        let mission = world.get_resource::<Mission>()?;
        let player = world.resource::<Player>();
        let arena = world.resource::<Arena>();
        let done = |i: &usize| mission.encounters[*i].state == FightState::Done;
        let props: Vec<Prop> = world
            .try_query::<&Prop>()
            .map(|mut q| q.iter(world).cloned().collect())
            .unwrap_or_default();
        // What was stood in the area and is no longer there.
        let mut left: Vec<Vec3> = props.iter().map(|p| p.home).collect();
        let mut spent = Vec::new();
        let barrels = arena.barrels.iter().copied();
        for home in barrels.chain(mission.props.iter().map(|p| p.0)) {
            match left.iter().position(|&at| at == home) {
                Some(i) => {
                    left.swap_remove(i);
                }
                None => spent.push(home.to_array()),
            }
        }
        Some(Self {
            offer,
            stage: mission.stage,
            paid: mission.paid,
            complete: mission.complete,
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
            seconds: mission.seconds,
            quarry: mission
                .quarry
                .map(|q| (mission.quarry_down, q.fled, q.encounter)),
            spent,
            opened: props
                .iter()
                .filter(|p| p.kind == PropKind::Locker && p.clock > 0.0)
                .map(|p| p.home.to_array())
                .collect(),
            shrines: world
                .try_query::<&Shrine>()
                .map(|mut q| q.iter(world).map(|s| s.pos.to_array()).collect()),
        })
    }

    /// Marks the area's recall as used.
    pub fn spend_recall(&mut self) {
        self.recall = false;
    }

    /// Brings a freshly started mission forward to where this one was left.
    pub fn apply(&self, world: &mut World) {
        if world.get_resource::<Mission>().is_none() {
            return;
        }
        let at = Vec3::from_array(self.at);
        // The hunted monster as it was first stood, and where it had got to.
        let mut quarry = None;
        {
            let mut mission = world.resource_mut::<Mission>();
            let mission = &mut *mission;
            let stage = self.stage.min(mission.plan.len() - 1);
            let passed = &mission.plan[..stage];
            let hunted = passed.contains(&Objective::Hunt);
            if passed.contains(&Objective::Retrieve) {
                mission.core = None;
            }
            // A drill that is through stays through.
            if passed.contains(&Objective::Hold)
                && let Some(drill) = &mut mission.drill
            {
                drill.running = true;
                drill.progress = 1.0;
                mission.encounters[drill.encounter].waves.clear();
            }
            mission.stage = stage;
            mission.config.objective = mission.plan[stage];
            mission.paid = self.paid;
            mission.complete = self.complete;
            for &i in &self.cleared {
                if let Some(encounter) = mission.encounters.get_mut(i) {
                    encounter.state = FightState::Done;
                    encounter.waves.clear();
                }
            }
            if let Some(found) = &mut mission.quarry {
                let first = *found;
                let (down, fled, encounter) = self.quarry.unwrap_or((hunted, 0, first.encounter));
                mission.quarry_down = down;
                found.fled = fled;
                if encounter < mission.encounters.len() {
                    found.encounter = encounter;
                }
                let room = mission.encounters[found.encounter].room;
                quarry = Some((first, *found, room, down));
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
            mission.seconds = self.seconds;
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
            world.resource_scope(|world, mut nav: Mut<NavField>| {
                nav.refresh(world.resource::<Arena>());
            });
        }
        let kept = quarry.and_then(|q| restore_quarry(world, q));
        let beaten: Vec<Entity> = world
            .query::<(Entity, &Enemy)>()
            .iter(world)
            .filter(|(entity, e)| self.cleared.contains(&e.gate) && Some(*entity) != kept)
            .map(|(entity, _)| entity)
            .collect();
        for entity in beaten {
            world.despawn(entity);
        }
        self.restore_props(world);
        world.resource_mut::<Stats>().iron = self.iron;
        let mut player = world.resource_mut::<Player>();
        player.pos = at;
        player.recall = self.recall.then_some(at);
    }

    /// Takes away what was used up, so that none of it counts twice.
    fn restore_props(&self, world: &mut World) {
        let mut spent = self.spent.clone();
        let mut gone = Vec::new();
        for (entity, mut prop) in world.query::<(Entity, &mut Prop)>().iter_mut(world) {
            if let Some(i) = spent.iter().position(|&s| same(s, prop.home)) {
                spent.swap_remove(i);
                gone.push(entity);
            } else if prop.kind == PropKind::Locker
                && self.opened.iter().any(|&s| same(s, prop.home))
            {
                prop.clock = 1.0;
            }
        }
        if let Some(left) = &self.shrines {
            gone.extend(
                world
                    .query::<(Entity, &Shrine)>()
                    .iter(world)
                    .filter(|(_, shrine)| !left.iter().any(|&s| same(s, shrine.pos)))
                    .map(|(entity, _)| entity),
            );
        }
        for entity in gone {
            world.despawn(entity);
        }
    }
}

/// Puts the hunted monster back where it had got to, or takes it away if it was
/// already down. Returns it if it is still to be hunted.
fn restore_quarry(
    world: &mut World,
    (first, now, room, down): (Quarry, Quarry, usize, bool),
) -> Option<Entity> {
    let entity = world
        .query::<(Entity, &Enemy)>()
        .iter(world)
        .find(|(_, e)| {
            e.species == first.species && e.traits == first.traits && e.gate == first.encounter
        })
        .map(|(entity, _)| entity)?;
    if down {
        world.despawn(entity);
        return None;
    }
    if now.encounter != first.encounter {
        let spot = world.resource::<Arena>().rooms[room].objective;
        if let Some(mut enemy) = world.get_mut::<Enemy>(entity) {
            enemy.gate = now.encounter;
            enemy.post = spot;
        }
        if let Some(mut body) = world.get_mut::<Body>(entity) {
            body.pos = spot;
            body.previous_pos = spot;
        }
        world.resource_mut::<Director>().release(now.encounter, []);
    }
    Some(entity)
}
