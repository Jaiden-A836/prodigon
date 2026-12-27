//! Everything anyone says, as tables of when and what.

use crate::world::Global;

/// Who is speaking.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Speaker {
    Marshal,
    Armorer,
    Gatekeeper,
    Vanguard,
    /// Someone brought in from outside.
    Survivor,
}

impl Speaker {
    /// The name shown with what they say.
    pub fn name(self) -> &'static str {
        match self {
            Self::Marshal => "MARSHAL VAEL",
            Self::Armorer => "ODE, ARMORER",
            Self::Gatekeeper => "SORN, GATEKEEPER",
            Self::Vanguard => "VANGUARD",
            Self::Survivor => "SURVIVOR",
        }
    }
}

/// How far the war has got, which decides what is talked about.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct War {
    /// People brought home.
    pub survivors: u32,
    pub completed: u32,
    pub bosses: u32,
    pub deaths: u32,
    /// The front the war stands on, from nought.
    pub front: u32,
}

/// Something that can be said once the war has got far enough.
struct Beat {
    who: Speaker,
    completed: u32,
    bosses: u32,
    deaths: u32,
    text: &'static str,
}

/// One line of story and when it may be said.
const fn beat(who: Speaker, completed: u32, bosses: u32, deaths: u32, text: &'static str) -> Beat {
    Beat {
        who,
        completed,
        bosses,
        deaths,
        text,
    }
}

use Speaker::{Armorer, Gatekeeper, Marshal, Vanguard};

const BEATS: &[Beat] = &[
    beat(
        Marshal,
        0,
        0,
        0,
        "Prodigon rebuilds every body it reaches. We stand on its lid.",
    ),
    beat(
        Marshal,
        0,
        0,
        0,
        "Mark the table, then take the gate. Bring back whatever still works.",
    ),
    beat(
        Marshal,
        1,
        0,
        0,
        "You came back. The scouts saw smoke out there that was not theirs.",
    ),
    beat(
        Marshal,
        3,
        0,
        0,
        "There are people alive in the ruins. I had stopped hoping.",
    ),
    beat(Marshal, 0, 1, 0, "A ruler is down. The machine noticed."),
    beat(
        Marshal,
        0,
        2,
        0,
        "Some of what you kill wears our name tags. Do not stop to read them.",
    ),
    beat(
        Armorer,
        0,
        0,
        0,
        "One pistol. It has never jammed. Do not ask it to do more.",
    ),
    beat(
        Armorer,
        1,
        0,
        0,
        "Bring me iron and I can do better than a pistol.",
    ),
    beat(
        Armorer,
        0,
        1,
        0,
        "That ruler's iron rings differently. I can feel it in the forge.",
    ),
    beat(
        Armorer,
        0,
        0,
        1,
        "That rack was someone's last week. It is yours now.",
    ),
    beat(
        Gatekeeper,
        0,
        0,
        0,
        "The gate only opens where the table points it.",
    ),
    beat(
        Gatekeeper,
        2,
        0,
        0,
        "Gate's warmer than it should be. It remembers where you went.",
    ),
    beat(
        Gatekeeper,
        0,
        1,
        0,
        "Something tried to come through last night. I closed it on its arm.",
    ),
    beat(
        Gatekeeper,
        0,
        0,
        1,
        "I watched the last one walk in. You walk the same way.",
    ),
    beat(
        Vanguard,
        0,
        0,
        0,
        "New one. Keep your visor shut down there.",
    ),
    beat(Vanguard, 0, 0, 0, "If it twitches, shoot it again."),
    beat(Vanguard, 0, 0, 0, "I sleep near the gate. In case."),
    beat(
        Vanguard,
        2,
        0,
        0,
        "Heard you cleared one. Drinks are imaginary but they are on me.",
    ),
    beat(Vanguard, 0, 1, 0, "A ruler? On your own? Show me how."),
    beat(
        Vanguard,
        0,
        0,
        1,
        "We lost one out there. The next one woke within the hour.",
    ),
    beat(
        Vanguard,
        5,
        0,
        0,
        "The quarter's getting loud. I like it loud.",
    ),
    beat(
        Speaker::Survivor,
        0,
        0,
        0,
        "We heard the walls moving at night. Then nothing.",
    ),
    beat(
        Speaker::Survivor,
        0,
        0,
        0,
        "Is it true you people do not sleep?",
    ),
    beat(
        Speaker::Survivor,
        3,
        0,
        0,
        "There were more of us by the pumps. Go and look.",
    ),
    beat(
        Speaker::Survivor,
        0,
        1,
        0,
        "The big one is dead? I did not think it could die.",
    ),
];

/// What `who` says now, the `turn`th time of asking. Newer news comes first.
pub fn line(who: Speaker, war: War, turn: usize) -> &'static str {
    let mut known: Vec<&Beat> = BEATS
        .iter()
        .filter(|b| {
            b.who == who
                && war.completed >= b.completed
                && war.bosses >= b.bosses
                && war.deaths >= b.deaths
        })
        .collect();
    known.sort_by_key(|b| std::cmp::Reverse(b.completed + b.bosses * 4 + b.deaths * 2));
    // What this front has uncovered is said before anything else.
    let news = FRONT_TALK
        .iter()
        .filter(|t| t.0 == who && t.1 == war.front)
        .map(|t| t.2);
    let all: Vec<&str> = news.chain(known.iter().map(|b| b.text)).collect();
    all.get(turn % all.len().max(1)).copied().unwrap_or("...")
}

/// What people talk about once a front has begun.
const FRONT_TALK: &[(Speaker, u32, &str)] = &[
    (
        Marshal,
        1,
        "The tags on those bodies are ours. I signed for every one.",
    ),
    (Armorer, 1, "I know these names. I fitted their plate."),
    (
        Vanguard,
        1,
        "I saw my old bunkmate down there. It did not see me.",
    ),
    (
        Marshal,
        2,
        "The plans for this place and for the machine are in one hand.",
    ),
    (
        Gatekeeper,
        2,
        "The gate was built before the war. Built for what?",
    ),
    (
        Armorer,
        2,
        "Every mould in my forge has the machine's stamp on it.",
    ),
    (
        Marshal,
        3,
        "You woke in a vault. So did I. Ask what filled it.",
    ),
    (Vanguard, 3, "I cannot remember being a child. Can you?"),
    (
        Gatekeeper,
        3,
        "When one of you dies, something below starts working.",
    ),
    (Marshal, 4, "It is decided. Now we hold what we chose."),
    (
        Vanguard,
        4,
        "The war did not end. It only changed its mind.",
    ),
];

/// How many fronts tell the story before the war runs on without end.
pub const FRONTS: u32 = 4;

/// What a front is about.
pub fn title(front: u32) -> &'static str {
    match front {
        0 => "HOLD THE LINE",
        1 => "THE NAMES",
        2 => "THE BUILDERS",
        3 => "THE VAULT",
        _ => "THE LONG WAR",
    }
}

/// The line over the radio on arriving in an area, then after each step of it.
pub fn radio(front: u32, stage: usize) -> (Speaker, &'static str) {
    let lines: [(Speaker, &str); 4] = match front {
        0 => [
            (Marshal, "This is what the machine does. Kill what it made."),
            (
                Speaker::Survivor,
                "Someone is out there? We are still alive!",
            ),
            (
                Marshal,
                "Survivors. Hold to the work; we will come for them.",
            ),
            (Marshal, "Done. Get back to the gate."),
        ],
        1 => [
            (Marshal, "We lost a squad near here. Watch for them."),
            (Marshal, "That one wore a name tag. Do not stop."),
            (Vanguard, "That was Harl. That was Harl's voice."),
            (Marshal, "Bring the tags home. Somebody should."),
        ],
        2 => [
            (Gatekeeper, "These walls match ours, stone for stone."),
            (Marshal, "The Bastion's founder signed this place too."),
            (Gatekeeper, "They did not fight the machine. They fed it."),
            (Marshal, "Enough. We argue at home, alive."),
        ],
        3 => [
            (
                Marshal,
                "There are vaults down there like the one you woke in.",
            ),
            (Vanguard, "They are full of us. Faces. Ours."),
            (Marshal, "It makes Vanguards. It always has."),
            (Marshal, "Come back. You are still who you chose to be."),
        ],
        _ => [
            (Marshal, "Same ground, new shape. Keep moving."),
            (
                Gatekeeper,
                "The gate is steady. Take your time, not too much.",
            ),
            (Marshal, "Nearly there."),
            (Marshal, "Another one held."),
        ],
    };
    lines[stage.min(3)]
}

/// How the war can be ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Ending {
    Seal,
    Break,
    Rule,
}

impl Ending {
    pub const ALL: [Self; 3] = [Self::Seal, Self::Break, Self::Rule];

    /// What the choice is called.
    pub fn name(self) -> &'static str {
        match self {
            Self::Seal => "SEAL THE PIT",
            Self::Break => "BREAK IT",
            Self::Rule => "TAKE THE CHAIR",
        }
    }

    /// The first rule of the war that follows.
    pub fn rule(self) -> Global {
        match self {
            Self::Seal => Global::Lull,
            Self::Break => Global::Scarcity,
            Self::Rule => Global::Warlords,
        }
    }
}

/// The arrival's lines, in order.
pub mod arrival {
    pub const WAKE: &str = "Up, Vanguard. Your cradle is open. Walk to the hall.";
    pub const SURGE: &str = "The gate! Something is coming through it. Shoot!";
    pub const HELD: &str = "Still breathing. Good. The war table is lit; pick where we strike.";
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everyone_always_has_something_to_say() {
        for who in [Marshal, Armorer, Gatekeeper, Vanguard] {
            for turn in 0..12 {
                assert_ne!(line(who, War::default(), turn), "...");
            }
        }
    }

    #[test]
    fn news_is_told_before_old_talk() {
        let war = War {
            completed: 1,
            bosses: 2,
            deaths: 0,
            survivors: 0,
            front: 0,
        };
        assert!(line(Marshal, war, 0).contains("name tags"));
    }

    #[test]
    fn the_radio_has_a_line_for_every_step_of_every_front() {
        for front in 0..6 {
            for stage in 0..5 {
                assert!(!radio(front, stage).1.is_empty());
            }
        }
        let war = War {
            front: 3,
            ..War::default()
        };
        assert!(line(Marshal, war, 0).contains("vault"));
    }
}
