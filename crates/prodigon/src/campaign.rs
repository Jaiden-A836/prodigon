//! The player's lasting progress: loading and saving it, and moving between the
//! base, missions and the pit.

use bevy::prelude::*;
use prodigon_sim::{
    Stats,
    base::{Base, Station},
    campaign::{Debrief, Offer, Profile, Upgrade},
    events::SimEvent,
    mission::Mission,
    player::Player,
    start_base, start_mission, start_run,
    weapons::Gun,
};

use crate::{controls::Look, settings::Store};

pub const PROFILE_FILE: &str = "profile.json";

/// The profile and everything about where the player is in the loop.
#[derive(Resource, Default)]
pub struct Campaign {
    pub profile: Profile,
    /// The missions on the table.
    pub offers: Vec<Offer>,
    /// Which of them the lift leads to.
    pub chosen: usize,
    /// The mission being played.
    pub deployed: Option<Offer>,
    /// What the last mission brought home, until it is collected.
    pub debrief: Option<Debrief>,
    /// The station whose panel is open.
    pub station: Option<Station>,
    /// True while fighting in the pit.
    pub pit: bool,
}

impl Campaign {
    pub fn new(profile: Profile) -> Self {
        let offers = profile.offers();
        Self {
            profile,
            offers,
            ..default()
        }
    }

    /// Fetches the table again after anything that changes it.
    pub fn refresh(&mut self) {
        self.offers = self.profile.offers();
        self.chosen = self.chosen.min(self.offers.len().saturating_sub(1));
    }
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos() as u64)
}

/// Reads the profile, giving a new one its own seed.
pub fn load(store: &Store) -> Profile {
    let mut profile: Profile = store.load_guarded(PROFILE_FILE);
    if profile.completed == 0 && profile.deployments == 0 {
        profile.seed = now();
    }
    profile
}

pub fn save(world: &World) {
    let profile = &world.resource::<Campaign>().profile;
    world
        .resource::<Store>()
        .save_guarded(PROFILE_FILE, profile);
}

/// Gives the player their loadout and the upgrades that travel with it.
fn equip(world: &mut World) {
    let profile = &world.resource::<Campaign>().profile;
    let arsenal = profile.arsenal();
    let plate = 10.0 * profile.owned(Upgrade::Plating) as f32;
    let quick = profile.owned(Upgrade::Grenade) as f32;
    let mut player = world.resource_mut::<Player>();
    player.arsenal = arsenal;
    player.arsenal.grenade_wait -= quick;
    player.vitals.capacity += plate;
    player.vitals.plating = player.vitals.capacity;
}

/// Back to the base.
pub fn go_home(world: &mut World) {
    let mut campaign = world.resource_mut::<Campaign>();
    campaign.deployed = None;
    campaign.station = None;
    campaign.pit = false;
    campaign.refresh();
    let completed = campaign.profile.completed;
    let base = Base {
        known: campaign.profile.slain.clone(),
    };
    start_base(world, completed, base);
    equip(world);
    face_the_way_out(world);
}

/// Points the view where the simulation stood the player facing.
fn face_the_way_out(world: &mut World) {
    let yaw = world.resource::<Player>().yaw;
    *world.resource_mut::<Look>() = Look { yaw, ..default() };
}

/// Rides the lift to the chosen mission.
pub fn deploy(world: &mut World) {
    let mut campaign = world.resource_mut::<Campaign>();
    let Some(offer) = campaign.offers.get(campaign.chosen).cloned() else {
        return go_home(world);
    };
    campaign.profile.launch();
    campaign.station = None;
    campaign.deployed = Some(offer.clone());
    let profile = &campaign.profile;
    let mut config = offer.config.clone();
    config.mark = profile.mark();
    config.frames = profile.unlocked.clone();
    config
        .frames
        .retain(|&f| f != prodigon_sim::weapons::Frame::Stub);
    save(world);
    start_mission(world, config);
    equip(world);
    face_the_way_out(world);
}

/// Into the old arenas for practice.
pub fn enter_pit(world: &mut World) {
    let mut campaign = world.resource_mut::<Campaign>();
    campaign.station = None;
    campaign.pit = true;
    start_run(world, now());
    equip(world);
    face_the_way_out(world);
}

/// Settles a death or an abandoned mission.
pub fn fallen(world: &mut World) {
    let score = world.resource::<Stats>().score;
    let mut campaign = world.resource_mut::<Campaign>();
    if campaign.pit {
        campaign.profile.best_pit = campaign.profile.best_pit.max(score);
    } else if campaign.deployed.take().is_some() {
        campaign.profile.died();
    }
    save(world);
}

/// Collects a successful mission.
pub fn extracted(world: &mut World) {
    let carried = world.resource::<Player>().arsenal.guns;
    let kept = world
        .get_resource::<Mission>()
        .is_some_and(Mission::contract_met);
    let mut campaign = world.resource_mut::<Campaign>();
    let Some(offer) = campaign.deployed.take() else {
        return;
    };
    let mut debrief = campaign.profile.extracted(&offer, carried);
    if kept {
        // The extra condition pays half as much again.
        let bonus = offer.scrap / 2;
        campaign.profile.scrap += bonus;
        debrief.scrap += bonus;
    }
    campaign.debrief = Some(debrief);
    campaign.refresh();
    save(world);
}

/// Takes the chosen reward and closes the report.
pub fn claim(campaign: &mut Campaign, gun: Option<Gun>) {
    if let Some(gun) = gun {
        campaign.profile.stash(gun);
    }
    campaign.debrief = None;
}

/// Writes down every kind of monster killed for the range and the trophy hall.
fn record_kills(
    mut events: MessageReader<SimEvent>,
    mut campaign: ResMut<Campaign>,
    base: Option<Res<Base>>,
) {
    for event in events.read() {
        if let SimEvent::EnemyKilled { species, .. } = *event
            && base.is_none()
        {
            campaign.profile.slew(species);
        }
    }
}

/// Keeps the profile and saves it.
pub struct CampaignPlugin;

impl Plugin for CampaignPlugin {
    fn build(&self, app: &mut App) {
        let profile = load(app.world().resource::<Store>());
        app.insert_resource(Campaign::new(profile))
            .add_systems(Update, record_kills)
            .add_systems(PostStartup, go_home);
    }
}
