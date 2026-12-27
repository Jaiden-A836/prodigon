//! Why an area is being entered: three pieces of work that lead into each other.

use crate::{mission::Objective, region::Region};

/// One piece of work in a situation.
#[derive(Clone, Copy, Debug)]
pub struct Step {
    /// How it is done.
    pub goal: Objective,
    /// What the player is told to do.
    pub label: &'static str,
    /// What the prompt says at the thing to be used.
    pub verb: &'static str,
}

/// A reason to be in an area.
#[derive(Clone, Copy, Debug)]
pub struct Situation {
    pub region: Region,
    pub name: &'static str,
    pub steps: [Step; 3],
}

const fn step(goal: Objective, label: &'static str, verb: &'static str) -> Step {
    Step { goal, label, verb }
}

/// A region's reason to be entered, as its three steps in order.
const fn situation(region: Region, name: &'static str, steps: [Step; 3]) -> Situation {
    Situation {
        region,
        name,
        steps,
    }
}

use Objective::{Hold, Hunt, Purge, Relight, Retrieve, Sabotage};
use Region::{AshFields, Cathedral, ColdStore, Foundry, Hospital, Pumpworks, Undercroft};

/// Every situation an area can be in.
pub const SITUATIONS: [Situation; 18] = [
    situation(
        Foundry,
        "COLD FURNACE",
        [
            step(Relight, "LIGHT THE BOILERS", "LIGHT THE BOILER"),
            step(Hold, "POUR SLAG THROUGH THE BARRICADE", "START THE POUR"),
            step(Purge, "BURN OUT THE NEST BELOW", ""),
        ],
    ),
    situation(
        Foundry,
        "ARMS TRAIN",
        [
            step(Relight, "THROW THE RAIL SWITCHES", "THROW THE SWITCH"),
            step(Purge, "CLEAR WHAT BLOCKS THE TRACK", ""),
            step(Retrieve, "TAKE THE FIRING CORE ABOARD", "TAKE THE CORE"),
        ],
    ),
    situation(
        Foundry,
        "MONSTER WORKS",
        [
            step(Relight, "CUT THE POWER TO THE LINES", "PULL THE BREAKER"),
            step(Hunt, "KILL THE LINE MASTER", ""),
            step(Sabotage, "MINE THE PRESSES AND GET OUT", "SET THE CHARGE"),
        ],
    ),
    situation(
        Pumpworks,
        "FLOODED QUARTER",
        [
            step(Relight, "OPEN THE DRAIN VALVES", "OPEN THE VALVE"),
            step(Purge, "CLEAR THE DRAINED FLOORS", ""),
            step(Retrieve, "BRING UP THE LOST CREW'S CORE", "TAKE THE CORE"),
        ],
    ),
    situation(
        Pumpworks,
        "POISONED WELL",
        [
            step(Hunt, "TRACE THE CARRIER", ""),
            step(Purge, "KILL THE SOURCE", ""),
            step(Relight, "FLUSH THE TANKS", "FLUSH THE TANK"),
        ],
    ),
    situation(
        Pumpworks,
        "BROKEN DAM",
        [
            step(Hold, "HOLD THE MAIN PUMP", "START THE PUMP"),
            step(Retrieve, "RECOVER THE GATE CORE", "TAKE THE CORE"),
            step(
                Sabotage,
                "BLOW THE DAM AND OUTRUN THE WATER",
                "SET THE CHARGE",
            ),
        ],
    ),
    situation(
        ColdStore,
        "LOST GARRISON",
        [
            step(Relight, "LIGHT THE BEACONS", "LIGHT THE BEACON"),
            step(Hold, "THAW THE FROZEN SQUAD", "START THE HEATER"),
            step(Retrieve, "BRING OUT THEIR LOG", "TAKE THE LOG"),
        ],
    ),
    situation(
        ColdStore,
        "THE MEAT LINE",
        [
            step(Relight, "STOP THE CONVEYORS", "STOP THE LINE"),
            step(Purge, "BREAK OPEN THE HOLDING PENS", ""),
            step(Hunt, "KILL THE FOREMAN", ""),
        ],
    ),
    situation(
        ColdStore,
        "WHITEOUT",
        [
            step(Retrieve, "FIND THE HEATER CORE", "TAKE THE CORE"),
            step(Relight, "RELIGHT THE STACKS", "LIGHT THE STACK"),
            step(Hold, "HOLD UNTIL THE ICE BREAKS", "OPEN THE DAMPER"),
        ],
    ),
    situation(
        Undercroft,
        "SILENT BELLS",
        [
            step(Retrieve, "FIND THE CLAPPER", "TAKE THE CLAPPER"),
            step(Relight, "RING THE BELLS", "RING THE BELL"),
            step(Hunt, "FACE WHAT ANSWERS", ""),
        ],
    ),
    situation(
        Undercroft,
        "OPEN GRAVES",
        [
            step(Purge, "SEAL THE OPEN GRAVES", ""),
            step(Retrieve, "TAKE THE GRAVE BOOK", "TAKE THE BOOK"),
            step(Hold, "BURN THE BOOK", "LIGHT THE PYRE"),
        ],
    ),
    situation(
        Undercroft,
        "FALSE GATE",
        [
            step(Hunt, "KILL THE GATE KEEPER", ""),
            step(Purge, "CUT THE GATE'S ANCHORS", ""),
            step(Sabotage, "COLLAPSE THE FALSE GATE", "SET THE CHARGE"),
        ],
    ),
    situation(
        Cathedral,
        "THE LAST MASS",
        [
            step(Relight, "LIGHT THE ALTAR CANDLES", "LIGHT THE CANDLE"),
            step(Hunt, "KILL THE ONE WHO PREACHES", ""),
            step(Hold, "HOLD THE NAVE WHILE THE BELL TOLLS", "RING THE BELL"),
        ],
    ),
    situation(
        Cathedral,
        "STOLEN RELICS",
        [
            step(Retrieve, "TAKE BACK THE RELIQUARY", "TAKE THE RELIC"),
            step(Purge, "CLEANSE THE CRYPT MOUTH", ""),
            step(Sabotage, "BRING DOWN THE FALSE IDOL", "SET THE CHARGE"),
        ],
    ),
    situation(
        AshFields,
        "SIGNAL FIRES",
        [
            step(Relight, "LIGHT THE SIGNAL FIRES", "LIGHT THE FIRE"),
            step(Hold, "HOLD UNTIL THE COLUMN PASSES", "RAISE THE FLAG"),
            step(Hunt, "KILL WHAT FOLLOWS THEM", ""),
        ],
    ),
    situation(
        AshFields,
        "BURIED GUNS",
        [
            step(Retrieve, "DIG OUT THE BREECH BLOCK", "TAKE THE BLOCK"),
            step(Relight, "RAISE THE OLD GUNS", "CRANK THE GUN"),
            step(Purge, "SHELL THE NEST IN THE OPEN", ""),
        ],
    ),
    situation(
        Hospital,
        "QUARANTINE",
        [
            step(Retrieve, "TAKE THE SERUM", "TAKE THE SERUM"),
            step(Hold, "HOLD THE DOORS WHILE IT BREWS", "START THE STILL"),
            step(Sabotage, "SEAL THE INFECTED WARDS", "SEAL THE WARD"),
        ],
    ),
    situation(
        Hospital,
        "NIGHT SHIFT",
        [
            step(Relight, "RESTORE THE WARD LAMPS", "THROW THE SWITCH"),
            step(Purge, "BURN THE GROWTHS", ""),
            step(Hunt, "PUT DOWN THE HEAD SURGEON", ""),
        ],
    ),
];

#[cfg(test)]
mod tests {
    use super::*;

    /// Each region has situations whose steps can all be played.
    #[test]
    fn every_region_has_situations_that_can_be_played_in_order() {
        for region in Region::ALL {
            assert!(SITUATIONS.iter().filter(|s| s.region == region).count() >= 2);
        }
        for s in &SITUATIONS {
            let goals = s.steps.map(|step| step.goal);
            // Each way of working appears once, and charges only go last.
            assert!(goals[0] != goals[1] && goals[1] != goals[2] && goals[0] != goals[2]);
            assert!(!goals[..2].contains(&Sabotage), "{}", s.name);
        }
    }
}
