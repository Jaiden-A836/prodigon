//! The player's lasting progress: loading and saving it, and moving between the
//! base, missions and the pit.

use bevy::{ecs::message::MessageCursor, prelude::*};
use prodigon_sim::boss::Distance;
use prodigon_sim::{
    Stats,
    base::{Base, Station},
    campaign::{Debrief, Offer, Profile, Upgrade},
    checkpoint::Checkpoint,
    events::SimEvent,
    garrison::Arrival,
    mission::Mission,
    player::Player,
    start_base, start_mission, start_run,
    story::{self, Speaker, War},
    surprise::SurpriseKind,
    weapons::Gun,
};
use prodigon_sim::{
    campaign as war,
    weapons::{Arsenal, SLOTS},
};
use prodigon_sim::{
    enemy::{Body, Enemy},
    start_siege,
    turmoil::EventKind,
};

use crate::{
    controls::Look,
    saves::Saves,
    settings::{SAVE_FILE, SaveData, Store},
};

/// Where progress was kept before there were slots.
pub const PROFILE_FILE: &str = "profile.json";

/// The profile and everything about where the player is in the loop.
#[derive(Resource, Default)]
pub struct Campaign {
    pub profile: Profile,
    /// The missions on the table.
    pub offers: Vec<Offer>,
    /// Which of them the lift leads to.
    pub chosen: usize,
    /// A mission has been picked at the table this visit, opening the gate.
    pub marked: bool,
    /// The daily war was picked instead of an area.
    pub daily: bool,
    /// What the last death cost, where it is not everything carried.
    pub toll: Option<String>,
    /// Seconds spent in the area being played.
    pub clock: f32,
    /// The Heart was picked instead of an area.
    pub heart: bool,
    /// Who is on the radio, what they say and for how much longer.
    pub radio: Option<(Speaker, &'static str, f32)>,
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
            debrief: profile.pending.clone(),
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

    /// The mission the lift leads to, as the table was left.
    pub fn picked(&self) -> Option<Offer> {
        if self.heart {
            Some(self.profile.heart_offer())
        } else if self.daily {
            Some(war::daily(today()).0)
        } else {
            self.offers.get(self.chosen).cloned()
        }
    }
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos() as u64)
}

/// Writes the game in play to its slot, and remembers it as the one to go back
/// to.
pub fn save(world: &mut World) {
    world.resource_scope(|world, mut saves: Mut<Saves>| {
        let profile = &world.resource::<Campaign>().profile;
        saves.write(world.resource::<Store>(), profile);
        if saves.current.is_none() {
            return;
        }
        let current = saves.current.clone();
        let mut data = world.resource_mut::<SaveData>();
        data.last = current;
        let data = data.clone();
        world.resource::<Store>().save(SAVE_FILE, &data);
    });
}

/// The weapons carried, with the upgrades that change them.
fn loadout(profile: &Profile) -> Arsenal {
    let mut arsenal = profile.arsenal();
    arsenal.grenade_wait -= profile.owned(Upgrade::Grenade) as f32;
    arsenal
}

/// Gives the player their loadout and the upgrades that travel with it.
fn equip(world: &mut World) {
    let profile = &world.resource::<Campaign>().profile;
    let arsenal = loadout(profile);
    let plate = 10.0 * profile.owned(Upgrade::Plating) as f32;
    let mut player = world.resource_mut::<Player>();
    player.arsenal = arsenal;
    player.vitals.capacity += plate;
    player.vitals.plating = player.vitals.capacity;
}

/// Puts what was chosen at a station into the player's hands at once.
fn rearm(world: &mut World) {
    let mut campaign = world.resource_mut::<Campaign>();
    if campaign.deployed.is_none() {
        // Suit modules and scouts change what is on offer.
        campaign.refresh();
        let arsenal = loadout(&campaign.profile);
        world.resource_mut::<Player>().arsenal = arsenal;
    }
}

/// Back to the base.
pub fn go_home(world: &mut World) {
    let mut campaign = world.resource_mut::<Campaign>();
    campaign.deployed = None;
    campaign.station = None;
    campaign.pit = false;
    campaign.marked = false;
    campaign.daily = false;
    campaign.heart = false;
    campaign.radio = None;
    campaign.refresh();
    let profile = &campaign.profile;
    let completed = profile.completed;
    let war = War {
        survivors: profile.survivors,
        completed,
        bosses: profile.bosses,
        deaths: profile.deaths,
        front: profile.front,
    };
    let known = profile.slain.clone();
    let newcomer = !world.resource::<Saves>().intro_seen;
    let base = Base {
        known,
        gate_open: false,
        arrival: newcomer.then(Arrival::default),
        war,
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
    campaign.refresh();
    let offer = campaign.picked();
    let Some(offer) = offer else {
        return go_home(world);
    };
    if offer.daily.is_none() && !offer.heart {
        campaign.profile.launch();
        save(world);
    }
    enter(world, offer);
}

/// Goes back into the area that was quit, at its last checkpoint. Says whether
/// there was one.
pub fn resume(world: &mut World) -> bool {
    let profile = &world.resource::<Campaign>().profile;
    let (Some(checkpoint), Some(offer)) = (profile.checkpoint.clone(), profile.unfinished()) else {
        return false;
    };
    // A siege keeps no checkpoint, so this one is for some other area.
    if offer.config.event == Some(EventKind::Siege) {
        world.resource_mut::<Campaign>().profile.checkpoint = None;
        return false;
    }
    world.resource_mut::<Campaign>().chosen = checkpoint.offer;
    enter(world, offer);
    checkpoint.apply(world);
    true
}

/// Builds an offered mission around the player.
fn enter(world: &mut World, offer: Offer) {
    let mut campaign = world.resource_mut::<Campaign>();
    campaign.station = None;
    campaign.pit = false;
    campaign.deployed = Some(offer.clone());
    campaign.clock = 0.0;
    let (who, words) = story::radio(campaign.profile.front, 0);
    campaign.radio = Some((who, words, RADIO));
    let profile = &campaign.profile;
    let mut config = offer.config;
    if let Some(day) = offer.daily {
        start_mission(world, config);
        let mut guns = [None; SLOTS];
        guns[0] = Some(Gun::plain(prodigon_sim::weapons::Frame::Stub));
        guns[1..].copy_from_slice(&war::daily(day).1);
        world.resource_mut::<Player>().arsenal = Arsenal::new(guns);
        face_the_way_out(world);
        return;
    }
    config.mark = profile.mark();
    config.frames = profile.unlocked.clone();
    config
        .frames
        .retain(|&f| f != prodigon_sim::weapons::Frame::Stub);
    if config.event == Some(EventKind::Siege) {
        let guards = world.resource::<Campaign>().profile.guards();
        start_siege(world, &config, guards);
        equip(world);
        // Facing the gate they come through.
        world.resource_mut::<Player>().yaw = 0.0;
        face_the_way_out(world);
        return;
    }
    start_mission(world, config);
    equip(world);
    face_the_way_out(world);
}

/// Keeps a note of the area each time a step of it is finished, and of the
/// recall once it is used.
fn keep_checkpoint(world: &mut World, mut seen: Local<MessageCursor<SimEvent>>) {
    let messages = world.resource::<Messages<SimEvent>>();
    let (mut cleared, mut recalled) = (false, false);
    for event in seen.read(messages) {
        cleared |= matches!(event, SimEvent::StageCleared);
        recalled |= matches!(event, SimEvent::Recalled);
    }
    let campaign = world.resource::<Campaign>();
    if !(cleared || recalled)
        || campaign
            .deployed
            .as_ref()
            .is_none_or(|o| o.daily.is_some() || o.heart)
    {
        return;
    }
    if cleared {
        let checkpoint = Checkpoint::take(world, campaign.chosen);
        world.resource_mut::<Campaign>().profile.checkpoint = checkpoint;
    } else if let Some(checkpoint) = &mut world.resource_mut::<Campaign>().profile.checkpoint {
        // Once per area: quitting does not give it back.
        checkpoint.spend_recall();
    } else {
        return;
    }
    save(world);
}

/// Into the old arenas for practice.
pub fn enter_pit(world: &mut World) {
    let mut campaign = world.resource_mut::<Campaign>();
    campaign.station = None;
    campaign.pit = true;
    campaign.radio = None;
    start_run(world, now());
    equip(world);
    face_the_way_out(world);
}

/// Settles a death or an abandoned mission.
pub fn fallen(world: &mut World) {
    let banked = world.get_resource::<Mission>().map_or(0, |m| m.banked);
    // Whatever stands nearest makes off with the best weapon.
    let at = world.resource::<Player>().pos;
    let killer = world
        .query::<(&Enemy, &Body)>()
        .iter(world)
        .filter(|(e, _)| !e.dead)
        .min_by(|a, b| a.1.pos.distance(at).total_cmp(&b.1.pos.distance(at)))
        .map(|(e, _)| e.species);
    let mut campaign = world.resource_mut::<Campaign>();
    // Nothing is at stake in the daily war.
    if campaign
        .deployed
        .as_ref()
        .is_some_and(|o| o.daily.is_some())
    {
        campaign.deployed = None;
        campaign.toll = Some("IT WAS THE DAILY WAR. NOTHING WAS AT STAKE".into());
        return;
    }
    if !campaign.pit && campaign.deployed.take().is_some() {
        if let Some(species) = killer {
            campaign.profile.robbed(species);
        }
        campaign.profile.died();
        campaign.profile.iron += banked;
        // Only an insured weapon is still in a slot.
        campaign.toll = campaign.profile.loadout[0]
            .map(|gun| format!("{} WAS RECOVERED. THE REST IS LOST", gun.name()));
    }
    save(world);
}

/// Collects a successful mission.
pub fn extracted(world: &mut World) {
    let carried = world.resource::<Player>().arsenal.guns;
    let found = world.resource::<Stats>().iron;
    let player = world.resource::<Player>();
    let sides: Vec<_> = world.get_resource::<Mission>().map_or_else(Vec::new, |m| {
        let met = m.sides.iter().filter(|s| s.met(m, player));
        met.map(|s| s.kind).collect()
    });
    let relieved = world
        .get_resource::<Mission>()
        .and_then(|m| m.surprise)
        .is_some_and(|s| s.done && s.kind == SurpriseKind::Squad);
    let kept_away = world.resource::<Distance>().kept_away();
    let avenged = world.get_resource::<Mission>().is_some_and(|m| m.avenged);
    let mut campaign = world.resource_mut::<Campaign>();
    let Some(offer) = campaign.deployed.take() else {
        return;
    };
    if let Some(day) = offer.daily {
        let seconds = campaign.clock as u32;
        campaign.profile.record_daily(day, seconds);
        campaign.debrief = Some(Debrief {
            iron: 0,
            choices: Vec::new(),
            unlocked: Vec::new(),
            parts: Vec::new(),
            regained: None,
        });
        save(world);
        return;
    }
    if offer.heart {
        campaign.profile.heart = true;
        campaign.profile.iron += offer.iron + found;
        campaign.heart = false;
        campaign.debrief = Some(Debrief {
            iron: offer.iron + found,
            choices: Vec::new(),
            unlocked: Vec::new(),
            parts: Vec::new(),
            regained: None,
        });
        campaign.refresh();
        save(world);
        return;
    }
    if offer.config.ruler.is_some() {
        campaign.profile.kept_away = kept_away;
    }
    let mut debrief = campaign.profile.extracted(&offer, carried, &sides);
    if avenged {
        debrief.regained = campaign.profile.avenge();
    }
    campaign.profile.iron += found;
    campaign.profile.survivors += u32::from(relieved);
    debrief.iron += found;
    // Kept with the save until a reward is taken or turned down.
    campaign.profile.pending = (!debrief.choices.is_empty()).then(|| debrief.clone());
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
    campaign.profile.pending = None;
}

/// Opens the slipgate once a mission is marked.
fn power_gate(campaign: Res<Campaign>, base: Option<ResMut<Base>>) {
    if let Some(mut base) = base
        && base.gate_open != campaign.marked
    {
        base.gate_open = campaign.marked;
    }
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

/// Days since the epoch, which is what the daily war is drawn from.
pub fn today() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() / 86_400)
}

/// Times the area being played.
fn run_clock(
    time: Res<Time>,
    screen: Res<State<crate::flow::Screen>>,
    mut campaign: ResMut<Campaign>,
) {
    if *screen.get() == crate::flow::Screen::InGame && campaign.deployed.is_some() {
        campaign.clock += time.delta_secs();
        if let Some((.., left)) = &mut campaign.radio {
            *left -= time.delta_secs();
            if *left <= 0.0 {
                campaign.radio = None;
            }
        }
    }
}

/// Seconds a radio line stays up.
const RADIO: f32 = 7.0;

/// Speaks up each time a step of an area is finished.
fn radio(
    mut events: MessageReader<SimEvent>,
    mission: Option<Res<Mission>>,
    mut campaign: ResMut<Campaign>,
) {
    let (mut cleared, mut complete) = (false, false);
    for event in events.read() {
        cleared |= matches!(event, SimEvent::StageCleared);
        complete |= matches!(event, SimEvent::ObjectiveComplete);
    }
    if let Some(mission) = mission
        && (cleared || complete)
        && campaign.deployed.is_some()
    {
        // The last line sends the player back to the gate.
        let line = if complete { 3 } else { mission.stage.min(2) };
        let (who, words) = story::radio(campaign.profile.front, line);
        campaign.radio = Some((who, words, RADIO));
    }
}

/// Keeps what was done when the window is closed. A war with no slot yet is
/// left without one.
fn save_on_exit(world: &mut World) {
    if !world.resource::<Messages<AppExit>>().is_empty()
        && world.resource::<Saves>().current.is_some()
    {
        save(world);
    }
}

/// Keeps the profile and saves it.
pub struct CampaignPlugin;

impl Plugin for CampaignPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnExit(crate::flow::Screen::Station), rearm);
        app.add_systems(
            Update,
            (record_kills, power_gate, keep_checkpoint, run_clock),
        )
        .add_systems(PostStartup, go_home)
        .add_systems(Update, radio)
        .add_systems(Last, save_on_exit);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use prodigon_sim::SimPlugin;

    /// A headless game with a war that writes to a folder of its own.
    fn app(name: &str) -> App {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/test-saves")
            .join(format!("{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut app = App::new();
        app.add_plugins(SimPlugin)
            .insert_resource(Campaign::new(Profile::new(7)))
            .insert_resource(Saves::default())
            .insert_resource(Store::at(dir))
            .init_resource::<SaveData>()
            .init_resource::<Look>();
        app
    }

    fn reloaded(world: &World) -> Profile {
        let mut saves = Saves::read(world.resource::<Store>(), &SaveData::default());
        let id = saves.list[0].id.clone();
        saves.open(&id).unwrap()
    }

    /// Quitting on the report keeps the reward, and taking it is written down.
    #[test]
    fn a_reward_survives_until_it_is_claimed() {
        let mut app = app("reward");
        let world = app.world_mut();
        deploy(world);
        extracted(world);
        let kept = Campaign::new(reloaded(world));
        let gun = kept.debrief.as_ref().unwrap().choices[0];

        claim(&mut world.resource_mut::<Campaign>(), Some(gun));
        save(world);
        let after = reloaded(world);
        assert!(after.pending.is_none());
        assert!(after.armory.contains(&gun));
    }

    /// An area that was quit comes back as the same mission.
    #[test]
    fn resume_returns_to_the_same_area() {
        let mut app = app("resume");
        let world = app.world_mut();
        deploy(world);
        let offer = world.resource::<Campaign>().deployed.clone().unwrap();
        let checkpoint = Checkpoint::take(world, 0);
        world.resource_mut::<Campaign>().profile.checkpoint = checkpoint;
        save(world);

        let profile = reloaded(world);
        world.insert_resource(Campaign::new(profile));
        go_home(world);
        assert!(resume(world));
        let deployed = world.resource::<Campaign>().deployed.clone().unwrap();
        assert_eq!(deployed.config.seed, offer.config.seed);
    }

    /// The upgrade stays after a visit to a station.
    #[test]
    fn rearming_keeps_the_grenade_upgrade() {
        let mut profile = Profile::new(7);
        let plain = loadout(&profile).grenade_wait;
        profile.upgrades.push(Upgrade::Grenade);
        assert_eq!(loadout(&profile).grenade_wait, plain - 1.0);
    }
}
