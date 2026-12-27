use super::*;

fn finish(profile: &mut Profile) -> Debrief {
    let offer = profile.offers().remove(0);
    profile.launch();
    let carried = profile.arsenal().guns;
    profile.extracted(&offer, carried)
}

#[test]
fn every_region_has_a_mission_and_the_first_weapons_are_won() {
    let mut profile = Profile::new(3);
    let offers = profile.offers();
    for region in Region::ALL {
        assert!(offers.iter().any(|o| o.config.region == region));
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
    assert_eq!(finish(&mut profile).choices.len(), 3);
}

#[test]
fn a_boss_waits_beside_the_other_missions_until_beaten() {
    let mut profile = Profile::new(5);
    profile.completed = BOSS_EVERY - 1;
    let offers = profile.offers();
    let boss = offers
        .iter()
        .position(|o| o.config.objective == Objective::Boss)
        .expect("a boss");
    assert!(offers.len() > 4);
    profile.launch();
    let carried = profile.arsenal().guns;
    profile.extracted(&offers[boss], carried);
    assert_eq!(profile.bosses, 1);
    assert!(!profile.boss_due());
}

#[test]
fn every_type_is_unlocked_in_time_and_offers_stay_fresh() {
    let mut profile = Profile::new(9);
    for _ in 0..30 {
        let offers = profile.offers();
        for (i, offer) in offers.iter().enumerate() {
            let pair = |o: &Offer| (o.config.region, o.config.objective);
            assert!(offers[i + 1..].iter().all(|o| pair(o) != pair(offer)));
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

    profile.scrap = 1000;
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
    assert_eq!(old.scrap, 7);
}

#[test]
fn the_workbench_charges_for_a_changed_gun() {
    let mut profile = Profile::new(8);
    profile.stash(Gun::plain(Frame::Riveter));
    profile.scrap = 100;
    let choices = profile.reforge(0, Part::Barrel);
    assert_eq!(choices.len(), 1);
    assert!(choices[0].barrel.is_some() && choices[0].is_legal());
    profile.fit(0, choices[0]);
    assert_eq!(profile.armory[0], choices[0]);
    assert!(profile.scrap < 100);
}
