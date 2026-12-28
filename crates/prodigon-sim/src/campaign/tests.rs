use super::*;
use crate::weapons::{Melee, Nade, Piece, Rarity, Sight, Slot};

fn finish(profile: &mut Profile) -> Debrief {
    // With nothing left on a front, the war moves on.
    if profile.offers().is_empty() {
        let pick = profile.choice().expect("a front to leave")[0];
        assert!(profile.advance(pick));
    }
    let offer = profile.offers().remove(0);
    profile.launch();
    let carried = profile.arsenal().guns;
    profile.extracted(&offer, carried, &[])
}

#[test]
fn every_region_has_a_mission_and_the_first_weapons_are_won() {
    let mut profile = Profile::new(3);
    let offers = profile.offers();
    for plan in profile.regions() {
        assert!(offers.iter().any(|o| o.config.region == plan.place));
    }
    let mut won = Vec::new();
    for _ in 0..3 {
        let debrief = finish(&mut profile);
        assert_eq!(debrief.choices.len(), 1);
        won.push(debrief.choices[0]);
    }
    for frame in [Frame::Riveter, Frame::Boiler, Frame::Lance] {
        assert!(won.contains(&Gun::plain(frame)), "{won:?}");
    }
    // An event may be offering more.
    assert!(finish(&mut profile).choices.len() >= 3);
}

#[test]
fn two_rulers_broken_move_the_war_to_the_next_front() {
    let mut profile = Profile::new(5);
    assert!(profile.choice().is_none());
    while profile.choice().is_none() {
        finish(&mut profile);
    }
    assert!(profile.bosses >= 2);
    let choice = profile.choice().expect("a choice");
    assert_eq!(choice.len(), 3);
    let names: Vec<String> = profile.regions().iter().map(|r| r.name.clone()).collect();
    assert!(profile.advance(choice[1]));
    assert_eq!((profile.front, profile.cleared), (1, 0));
    assert_eq!(profile.globals, vec![choice[1]]);
    assert!(profile.regions().iter().all(|r| !names.contains(&r.name)));
    assert!(!profile.advance(choice[0]), "only once per front");
}

#[test]
fn every_type_is_unlocked_in_time_and_offers_stay_fresh() {
    let mut profile = Profile::new(9);
    for _ in 0..30 {
        let offers = profile.offers();
        for (i, offer) in offers.iter().enumerate() {
            assert!(offers[i + 1..].iter().all(|o| o.area != offer.area));
        }
        for gun in finish(&mut profile).choices {
            assert!(gun.is_legal(), "{gun:?}");
        }
    }
    assert_eq!(profile.unlocked.len(), Frame::ALL.len());
}

#[test]
fn death_takes_what_was_carried_and_nothing_else() {
    let mut profile = Profile::new(1);
    profile.stash(Gun::plain(Frame::Boiler));
    profile.stash(Gun::plain(Frame::Lance));
    profile.equip(0, 0);
    profile.launch();
    profile.died();
    assert_eq!(profile.loadout, [None; CARRIED]);
    assert_eq!(profile.armory, vec![Gun::plain(Frame::Lance)]);

    profile.iron = 1000;
    assert!(profile.upgrade(Upgrade::Insurance));
    profile.equip(0, 0);
    profile.died();
    assert_eq!(profile.loadout[0], Some(Gun::plain(Frame::Lance)));
}

#[test]
fn a_save_reads_back_and_survives_what_it_does_not_know() {
    let mut profile = Profile::new(4);
    profile.stash(Gun::named(1, 2));
    profile.stash(Gun::plain(Frame::Toll));
    profile.equip(1, 2);
    let text = serde_json::to_string(&profile).unwrap();
    assert_eq!(serde_json::from_str::<Profile>(&text).unwrap(), profile);

    let damaged = text
        .replace("\"Stub\"", "\"Raygun\"")
        .replace("\"version\":1,", "\"version\":1,\"later\":true,");
    let read: Profile = serde_json::from_str(&damaged).unwrap();
    assert_eq!(read.armory.len(), 1);
    assert!(read.unlocked.is_empty());
    let old: Profile = serde_json::from_str("{\"scrap\":7}").unwrap();
    assert_eq!(old.iron, 7);
}

#[test]
fn parts_move_between_the_shelf_and_the_gun() {
    let mut profile = Profile::new(8);
    profile.stash(Gun::plain(Frame::Riveter));
    let scope = Piece::Sight(Sight::Scope);
    profile.parts = vec![scope, Piece::Sight(Sight::Ring)];
    assert!(profile.fit_part(0, 0));
    assert_eq!(profile.armory[0].part(Slot::Sight), Some(scope));
    assert_eq!(profile.parts.len(), 1);
    // Swapping sends the old one back to the shelf.
    assert!(profile.fit_part(0, 0));
    assert_eq!(profile.parts, vec![scope]);
    profile.strip(0, Slot::Sight);
    assert_eq!(profile.parts.len(), 2);
    assert_eq!(profile.armory[0].fitted(), 0);
}

#[test]
fn the_armorer_sells_each_part_once_and_raises_grades() {
    let mut profile = Profile::new(8);
    profile.stash(Gun::plain(Frame::Riveter));
    profile.iron = 5000;
    assert!(profile.buy_part(0));
    assert!(!profile.buy_part(0));
    assert_eq!(profile.parts.len(), 1);
    while profile.raise(0) {}
    assert_eq!(profile.armory[0].rarity, Rarity::Epic);
    let spent = 5000 - profile.iron;
    profile.break_part(0);
    profile.break_up(0);
    assert!(5000 - profile.iron > 0 && spent > 0);
}

#[test]
fn grenades_and_blades_are_earned_or_bought() {
    let mut profile = Profile::new(2);
    assert_eq!(profile.arsenal().nade, None);
    finish(&mut profile);
    assert_eq!(profile.arsenal().nade, Some(Nade::Frag));
    profile.iron = 1000;
    assert!(profile.take_nade(Nade::Cold));
    assert!(profile.take_blade(Melee::Hammer));
    let left = profile.iron;
    assert!(profile.take_blade(Melee::Fists) && profile.take_blade(Melee::Hammer));
    assert_eq!(profile.iron, left);
}

#[test]
fn a_death_leaves_a_nemesis_to_win_the_gun_back_from() {
    let mut profile = Profile::new(8);
    profile.stash(Gun::plain(Frame::Boiler));
    profile.equip(0, 0);
    profile.launch();
    profile.robbed(crate::enemy::Species::Hulk);
    profile.died();
    let nemesis = profile.nemesis.expect("a nemesis");
    assert_eq!(nemesis.gun, Gun::plain(Frame::Boiler));
    assert_eq!(
        profile
            .offers()
            .iter()
            .filter(|o| o.config.nemesis.is_some())
            .count(),
        1
    );
    for _ in 0..3 {
        finish(&mut profile);
    }
    assert!(profile.nemesis.expect("still there").wears_you());
    let gun = profile.avenge().expect("won back");
    assert!(gun.rarity > nemesis.gun.rarity);
    assert!(profile.nemesis.is_none() && profile.armory.contains(&gun));
}

#[test]
fn events_are_answered_and_recruits_and_wagers_are_paid_for() {
    use crate::turmoil::{Post, Wager};
    let mut profile = Profile::new(12);
    for _ in 0..3 {
        finish(&mut profile);
    }
    assert!(!profile.events.is_empty());
    let marked = profile
        .offers()
        .iter()
        .filter(|o| o.config.event.is_some())
        .count();
    assert!(marked >= 1);
    profile.survivors = 2;
    profile.iron = 500;
    assert!(profile.recruit(Post::Guard(0)) && profile.recruit(Post::Scout));
    assert!(!profile.recruit(Post::Forge), "no one left to train");
    for wager in Wager::ALL {
        profile.toggle(wager);
    }
    assert_eq!(profile.wagers.len(), 3);
    assert!(profile.offers().iter().all(|o| o.config.rules.luck == 3));
    finish(&mut profile);
    assert!(profile.wagers.is_empty());
}

#[test]
fn modules_are_bought_once_and_two_are_worn() {
    use crate::gear::Module;
    let mut profile = Profile::new(2);
    profile.iron = 2000;
    for module in [Module::Padding, Module::Grapple, Module::Salvager] {
        assert!(profile.wear(module));
    }
    assert_eq!(
        profile.worn,
        [Some(Module::Grapple), Some(Module::Salvager)]
    );
    let spent = 2000 - profile.iron;
    assert!(profile.wear(Module::Padding));
    assert_eq!(2000 - profile.iron, spent, "owned already");
    assert!(
        profile
            .offers()
            .iter()
            .all(|o| o.config.modules == profile.worn)
    );
}

#[test]
fn the_daily_war_is_the_same_for_a_day_and_keeps_the_best_time() {
    let (one, guns) = crate::campaign::daily(900);
    let (two, again) = crate::campaign::daily(900);
    assert_eq!(one.config.seed, two.config.seed);
    assert_eq!(guns, again);
    assert_ne!(one.config.seed, crate::campaign::daily(901).0.config.seed);
    let mut profile = Profile::new(2);
    profile.record_daily(900, 300);
    profile.record_daily(900, 400);
    assert_eq!(profile.daily_best, Some((900, 300)));
    profile.record_daily(901, 500);
    assert_eq!(profile.daily_best, Some((901, 500)));
}

#[test]
fn the_heart_ends_the_story_and_the_war_runs_on() {
    use crate::story::Ending;
    let mut profile = Profile::new(4);
    profile.front = 3;
    for (r, plan) in profile.regions().iter().enumerate().take(2) {
        profile.cleared |= crate::world::bit(r, plan.areas.len() - 1);
    }
    assert!(profile.choice().is_none());
    assert!(profile.heart_open());
    let offer = profile.heart_offer();
    assert!(offer.heart && offer.config.ruler.is_some());
    assert!(!profile.conclude(Ending::Seal), "not before it is beaten");
    profile.heart = true;
    assert!(profile.conclude(Ending::Seal));
    assert_eq!(profile.front, 4);
    assert!(profile.globals.contains(&Ending::Seal.rule()));
    assert!(!profile.heart_open());
}

#[test]
fn unknown_values_do_not_lose_the_slot() {
    let text = r#"{"completed":2,"nemesis":{"gone":1},"worn":["Gone"],"ending":"Gone",
        "blade":"Gone","nade":"Gone","history":[["Gone","Gone"]]}"#;
    let profile: Profile = serde_json::from_str(text).unwrap();
    assert_eq!(profile.completed, 2);
    assert_eq!(profile.worn, [None; MODULE_SLOTS]);
    assert_eq!(profile.blade, Melee::Fists);
    assert!(profile.nemesis.is_none() && profile.ending.is_none());
    assert!(profile.nade.is_none() && profile.history.is_empty());
}

#[test]
fn lifting_a_siege_leaves_the_ruler_standing() {
    let mut profile = Profile::new(3);
    let mut offer = profile.offers().remove(0);
    offer.config.ruler = profile.heart_offer().config.ruler;
    offer.config.event = Some(EventKind::Siege);
    profile.launch();
    let carried = profile.arsenal().guns;
    profile.extracted(&offer, carried, &[]);
    assert_eq!(profile.cleared, 0);
    assert!(profile.recent_rulers.is_empty());
}
