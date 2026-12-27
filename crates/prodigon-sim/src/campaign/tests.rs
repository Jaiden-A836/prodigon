use super::*;

fn finish(profile: &mut Profile) -> Debrief {
    let offer = profile.offers().remove(0);
    profile.launch();
    let carried = profile.arsenal().guns;
    profile.extracted(&offer, carried)
}

#[test]
fn the_first_missions_hand_out_the_arena_weapons() {
    let mut profile = Profile::new(3);
    for frame in [Frame::Riveter, Frame::Boiler, Frame::Lance] {
        let debrief = finish(&mut profile);
        assert_eq!(debrief.choices, vec![Gun::plain(frame)]);
        profile.stash(debrief.choices[0]);
    }
    assert_eq!(finish(&mut profile).choices.len(), 3);
    assert_eq!(profile.offers()[0].config.objective, Objective::Boss);
}

#[test]
fn every_type_is_unlocked_in_time_and_offers_stay_fresh() {
    let mut profile = Profile::new(9);
    for _ in 0..30 {
        let offers = profile.offers();
        if let [first, second, ..] = &offers[..] {
            assert_ne!(
                (first.config.region, first.config.objective),
                (second.config.region, second.config.objective)
            );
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
