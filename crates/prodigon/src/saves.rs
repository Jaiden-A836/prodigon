//! Save slots: any number of them, one file each, and the one being played.

use bevy::prelude::*;
use prodigon_sim::campaign::Profile;
use serde::{Deserialize, Serialize};

use crate::{
    campaign::PROFILE_FILE,
    flow::Screen,
    settings::{SAVE_FILE, SaveData, Store},
};

/// Where the slots live, inside the game's folder.
const FOLDER: &str = "saves";
/// The longest name a slot can be given.
pub const NAME_LENGTH: usize = 24;

/// One saved game.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Slot {
    pub name: String,
    /// When it was last written, in seconds since 1970.
    pub saved_at: u64,
    /// Seconds played.
    pub played: u64,
    pub intro_seen: bool,
    pub profile: Profile,
}

/// A slot and the name of its file.
#[derive(Clone, Debug)]
pub struct Entry {
    pub id: String,
    pub slot: Slot,
}

/// The slot in play, and every other one on disk.
#[derive(Resource, Debug, Default)]
pub struct Saves {
    /// The file the game in play is written to, once it has one.
    pub current: Option<String>,
    pub name: String,
    pub played: f64,
    pub intro_seen: bool,
    /// Every slot, the newest first.
    pub list: Vec<Entry>,
    /// The last write to disk did not go through.
    pub failed: bool,
}

fn path(id: &str) -> String {
    format!("{FOLDER}/{id}.json")
}

/// Seconds since 1970.
fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// A profile for a new war, with a world of its own.
pub fn fresh_profile() -> Profile {
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(1, |d| d.as_nanos() as u64);
    Profile::new(seed)
}

impl Saves {
    /// Reads the slots, taking in progress from before there were any.
    pub fn read(store: &Store, data: &SaveData) -> Self {
        let mut saves = Self::default();
        saves.refresh(store);
        if store.names(FOLDER).is_empty()
            && !store.exists(&path("slot-1"))
            && let Some(profile) = store.read_guarded::<Profile>(PROFILE_FILE)
            && (profile.completed > 0 || profile.deployments > 0)
        {
            let slot = Slot {
                name: "VANGUARD 1".into(),
                saved_at: now(),
                intro_seen: data.intro_seen,
                profile,
                ..default()
            };
            store.save_guarded(&path("slot-1"), &slot);
            saves.refresh(store);
        }
        // Once a slot holds it, the old file must not come back after a delete.
        if !saves.list.is_empty() {
            store.retire(PROFILE_FILE);
        }
        saves
    }

    /// Lists the folder again.
    pub fn refresh(&mut self, store: &Store) {
        self.list = store
            .names(FOLDER)
            .into_iter()
            .filter_map(|id| {
                let Some(slot) = store.read_guarded(&path(&id)) else {
                    warn!("save {id} cannot be read; it is left on disk as it is");
                    return None;
                };
                Some(Entry { id, slot })
            })
            .collect();
        self.list
            .sort_by(|a, b| (b.slot.saved_at, &b.id).cmp(&(a.slot.saved_at, &a.id)));
    }

    /// The listed slot with this id, if there is one.
    pub fn entry(&self, id: &str) -> Option<&Entry> {
        self.list.iter().find(|e| e.id == id)
    }

    /// An id no slot has, nor any file on disk, readable or not.
    fn unused(&self, store: &Store) -> String {
        (1..)
            .map(|i| format!("slot-{i}"))
            .find(|id| {
                self.entry(id).is_none()
                    && self.current.as_ref() != Some(id)
                    && !store.exists(&path(id))
            })
            .unwrap_or_default()
    }

    /// A name for a new slot that no other has.
    fn new_name(&self) -> String {
        (self.list.len() + 1..)
            .map(|i| format!("VANGUARD {i}"))
            .find(|name| self.list.iter().all(|e| &e.slot.name != name))
            .unwrap_or_default()
    }

    /// Starts a war that no file holds yet.
    pub fn begin(&mut self) -> Profile {
        self.current = None;
        self.name = self.new_name();
        self.played = 0.0;
        self.intro_seen = false;
        fresh_profile()
    }

    /// Takes a slot up, giving back its progress.
    pub fn open(&mut self, id: &str) -> Option<Profile> {
        let slot = self.entry(id)?.slot.clone();
        self.current = Some(id.to_string());
        self.name = slot.name;
        self.played = slot.played as f64;
        self.intro_seen = slot.intro_seen;
        Some(slot.profile)
    }

    /// Writes the game in play into its own slot, making one if it has none.
    pub fn write(&mut self, store: &Store, profile: &Profile) {
        let id = match &self.current {
            Some(id) => id.clone(),
            None => self.unused(store),
        };
        if self.name.is_empty() {
            self.name = self.new_name();
        }
        let slot = Slot {
            name: self.name.clone(),
            saved_at: now(),
            played: self.played as u64,
            intro_seen: self.intro_seen,
            profile: profile.clone(),
        };
        self.failed = !store.save_guarded(&path(&id), &slot);
        if !self.failed {
            self.current = Some(id);
        }
        self.refresh(store);
    }

    /// Writes the game in play over another slot, or into a new one, and carries
    /// on from there. The slot written over keeps its name.
    pub fn write_to(&mut self, store: &Store, id: Option<&str>, profile: &Profile) {
        let over = id
            .and_then(|id| self.entry(id))
            .map(|e| (e.id.clone(), e.slot.name.clone()));
        let before = (self.current.clone(), self.name.clone());
        match over {
            Some((id, name)) => {
                self.name = name;
                self.current = Some(id);
            }
            None => {
                self.current = None;
                self.name = self.new_name();
            }
        }
        self.write(store, profile);
        if self.failed {
            (self.current, self.name) = before;
        }
    }

    /// Gives a slot a new name.
    pub fn rename(&mut self, store: &Store, id: &str, name: &str) {
        let name: String = name.trim().chars().take(NAME_LENGTH).collect();
        let Some(mut slot) = self.entry(id).map(|e| e.slot.clone()) else {
            return;
        };
        if name.is_empty() {
            return;
        }
        if self.current.as_deref() == Some(id) {
            self.name.clone_from(&name);
        }
        slot.name = name;
        self.failed = !store.save_guarded(&path(id), &slot);
        self.refresh(store);
    }

    /// Makes a duplicate of a slot.
    pub fn copy(&mut self, store: &Store, id: &str) {
        let Some(mut slot) = self.entry(id).map(|e| e.slot.clone()) else {
            return;
        };
        slot.name = format!("{} COPY", slot.name)
            .chars()
            .take(NAME_LENGTH)
            .collect();
        slot.saved_at = now();
        let id = self.unused(store);
        self.failed = !store.save_guarded(&path(&id), &slot);
        self.refresh(store);
    }

    /// Removes a slot for good.
    pub fn delete(&mut self, store: &Store, id: &str) {
        store.remove(&path(id));
        if self.current.as_deref() == Some(id) {
            self.current = None;
        }
        self.refresh(store);
    }
}

/// A date from seconds since 1970, as year-month-day.
pub fn date(seconds: u64) -> String {
    let days = (seconds / 86_400) as i64 + 719_468;
    let era = days / 146_097;
    let day_of_era = days - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted + 2) / 5 + 1;
    let month = if shifted < 10 {
        shifted + 3
    } else {
        shifted - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!("{year}-{month:02}-{day:02}")
}

/// Counts the time spent playing.
fn clock(time: Res<Time>, state: Res<State<Screen>>, mut saves: ResMut<Saves>) {
    if matches!(state.get(), Screen::InGame | Screen::Station) {
        saves.played += f64::from(time.delta_secs());
    }
}

/// Remembers the slot in play as the one to go back to, however it was taken up.
fn remember(saves: Res<Saves>, store: Res<Store>, mut data: ResMut<SaveData>) {
    if saves.is_changed() && saves.current.is_some() && data.last != saves.current {
        data.last.clone_from(&saves.current);
        store.save(SAVE_FILE, &*data);
    }
}

/// Keeps the play clock and which slot was played last.
pub struct SavesPlugin;

impl Plugin for SavesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (clock, remember));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store(name: &str) -> Store {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/test-saves")
            .join(format!("{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        Store::at(dir)
    }

    /// Slots can be created, duplicated, renamed and removed.
    #[test]
    fn slots_are_made_copied_renamed_and_deleted() {
        let store = store("slots");
        let mut saves = Saves::default();
        let mut profile = saves.begin();
        saves.write(&store, &profile);
        let first = saves.current.clone().unwrap();

        profile.iron = 90;
        saves.write_to(&store, None, &profile);
        assert_eq!(saves.list.len(), 2);
        assert_ne!(saves.current.as_ref(), Some(&first));

        saves.write_to(&store, Some(&first), &profile);
        assert_eq!(saves.list.len(), 2);
        assert_eq!(saves.entry(&first).unwrap().slot.profile.iron, 90);

        saves.rename(&store, &first, "  The Long War  ");
        saves.copy(&store, &first);
        assert_eq!(saves.list.len(), 3);
        assert!(
            saves
                .list
                .iter()
                .any(|e| e.slot.name == "The Long War COPY")
        );

        saves.delete(&store, &first);
        assert_eq!(saves.list.len(), 2);
        assert_eq!(saves.current, None);
        // A deleted slot stays deleted, its backup with it.
        saves.refresh(&store);
        assert!(saves.entry(&first).is_none());
    }

    /// A saved slot loads with the progress it was given.
    #[test]
    fn a_slot_reads_back_what_was_written() {
        let store = store("round");
        let mut saves = Saves::default();
        let mut profile = saves.begin();
        profile.completed = 3;
        saves.intro_seen = true;
        saves.played = 125.0;
        saves.write(&store, &profile);

        let mut again = Saves::read(&store, &SaveData::default());
        let id = again.list[0].id.clone();
        assert_eq!(again.open(&id), Some(profile));
        assert!(again.intro_seen);
        assert_eq!(again.played as u64, 125);
    }

    /// Progress from before slots existed is kept as a slot.
    #[test]
    fn old_progress_becomes_the_first_slot() {
        let store = store("migrate");
        let mut old = Profile::new(7);
        old.completed = 2;
        store.save_guarded(PROFILE_FILE, &old);
        let data = SaveData {
            intro_seen: true,
            ..default()
        };
        let saves = Saves::read(&store, &data);
        assert_eq!(saves.list.len(), 1);
        assert_eq!(saves.list[0].slot.profile, old);
        assert!(saves.list[0].slot.intro_seen);
        // Read again, it is not taken in twice.
        let mut again = Saves::read(&store, &data);
        assert_eq!(again.list.len(), 1);
        // Nor does it come back once that slot is deleted.
        again.delete(&store, "slot-1");
        assert!(Saves::read(&store, &data).list.is_empty());
    }

    /// A slot that cannot be read is never written over.
    #[test]
    fn a_damaged_slot_keeps_its_file() {
        let store = store("damaged");
        store.save_guarded(&path("slot-1"), &"not a slot");
        let mut saves = Saves::read(&store, &SaveData::default());
        assert!(saves.list.is_empty());
        let profile = saves.begin();
        saves.write(&store, &profile);
        assert_eq!(saves.current.as_deref(), Some("slot-2"));
        assert_eq!(
            store.read_guarded::<String>(&path("slot-1")).as_deref(),
            Some("not a slot")
        );
    }

    #[test]
    fn dates_follow_the_calendar() {
        assert_eq!(date(0), "1970-01-01");
        assert_eq!(date(951_782_400), "2000-02-29");
        assert_eq!(date(1_798_329_600), "2026-12-27");
    }
}
