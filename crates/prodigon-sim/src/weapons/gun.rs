//! What a weapon is: one of sixteen types, a grade and up to six parts. All
//! of it is plain data, so a gun can be saved exactly as it was found.

use crate::gear::{Curse, Power};
use fastrand::Rng;
use serde::{Deserialize, Serialize};

use super::items::{Piece, Rarity, Sight, Slot, Stat, Stock, fits_sight};

/// How a type delivers its damage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Delivery {
    /// Instant lines.
    Ray,
    /// Something that flies.
    Shot,
    /// Everything in a cone in front.
    Cone,
    /// A bolt that jumps from enemy to enemy.
    Chain,
}

/// The fixed numbers of a weapon type.
pub struct FrameSpec {
    pub name: &'static str,
    /// What it is for, in a few words.
    pub job: &'static str,
    pub secondary: &'static str,
    pub delivery: Delivery,
    pub damage: f32,
    /// Lines, pellets or projectiles per shot.
    pub pellets: u32,
    /// Cone half angle in radians.
    pub spread: f32,
    pub range: f32,
    pub cooldown: f32,
    pub secondary_cooldown: f32,
    /// Knockback speed per pellet against a small body.
    pub force: f32,
}

macro_rules! frames {
    ($($id:ident: $name:literal, $job:literal, $second:literal, $delivery:ident,
       $damage:literal, $pellets:literal, $spread:literal, $range:literal,
       $cooldown:literal, $again:literal, $force:literal;)*) => {
        /// The weapon type.
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
        pub enum Frame {
            #[default]
            $($id,)*
        }

        impl Frame {
            pub const ALL: &'static [Self] = &[$(Self::$id,)*];

            pub fn spec(self) -> &'static FrameSpec {
                match self {
                    $(Self::$id => &FrameSpec {
                        name: $name,
                        job: $job,
                        secondary: $second,
                        delivery: Delivery::$delivery,
                        damage: $damage,
                        pellets: $pellets,
                        spread: $spread,
                        range: $range,
                        cooldown: $cooldown,
                        secondary_cooldown: $again,
                        force: $force,
                    },)*
                }
            }
        }
    };
}

frames! {
    Stub: "STUB", "RELIABLE STARTER", "FAN THE HAMMER", Ray, 22.0, 1, 0.004, 45.0, 0.3, 2.5, 3.0;
    Riveter: "RIVETER", "STEADY PRESSURE", "VOLLEY", Ray, 14.0, 1, 0.014, 45.0, 0.11, 0.8, 3.0;
    Boiler: "BOILER", "CLEAR CLOSE SPACE", "SHOVE", Ray, 10.0, 11, 0.1, 20.0, 0.75, 2.0, 1.7;
    Lance: "LANCE", "DELETE ONE TARGET", "SIGHT", Ray, 120.0, 1, 0.0, 80.0, 1.2, 0.0, 12.0;
    Spiker: "SPIKER", "PIN THEM DOWN", "RIP SPIKES", Shot, 26.0, 1, 0.01, 40.0, 0.32, 3.0, 4.0;
    Mortar: "SLAG MORTAR", "DENY GROUND", "AIRBURST", Shot, 55.0, 1, 0.01, 40.0, 0.95, 0.3, 8.0;
    Ripsaw: "RIPSAW", "BANK SHOTS", "RECALL", Shot, 45.0, 1, 0.0, 40.0, 0.8, 0.3, 6.0;
    ArcCoil: "ARC COIL", "THIN THE CROWD", "ARC ROD", Chain, 17.0, 1, 0.0, 18.0, 0.18, 7.0, 1.0;
    Harpoon: "HARPOON", "CONTROL THE FIGHT", "REEL", Shot, 80.0, 1, 0.0, 45.0, 1.0, 1.5, 10.0;
    Ram: "PISTON RAM", "MELEE BURST", "DASH", Cone, 85.0, 1, 0.0, 3.4, 0.6, 1.6, 26.0;
    Furnace: "FURNACE HOSE", "BURN GROUPS", "FUEL", Cone, 7.0, 1, 0.0, 7.5, 0.1, 3.0, 0.6;
    Lodestone: "LODESTONE", "TURN THEIR FIRE", "CATCH", Shot, 30.0, 1, 0.03, 40.0, 0.35, 0.2, 7.0;
    Limpet: "LIMPET", "SET TRAPS", "DETONATE", Shot, 70.0, 1, 0.01, 30.0, 0.7, 0.3, 9.0;
    Toll: "TOLL", "BREAK WIND-UPS", "PEAL", Cone, 45.0, 1, 0.0, 14.0, 1.4, 6.0, 9.0;
    Choir: "CHOIR", "SEND HELPERS", "RECALL", Shot, 14.0, 1, 0.3, 30.0, 0.9, 1.0, 2.0;
    Crucible: "CRUCIBLE", "END THE ROOM", "NONE", Shot, 40.0, 1, 0.0, 60.0, 2.0, 0.0, 3.0;
    Twinspit: "TWINSPIT", "A BARREL PER TRIGGER", "OTHER BARREL", Ray, 13.0, 1, 0.01, 40.0, 0.17, 0.17, 2.0;
    Flare: "FLARE PISTOL", "MARK AND BURN", "SIGNAL", Shot, 30.0, 1, 0.005, 40.0, 0.7, 5.0, 3.0;
    Coachlock: "COACHLOCK", "ONE VAST SHOT", "HIP BLAST", Ray, 170.0, 1, 0.002, 45.0, 2.0, 3.5, 24.0;
    Punch: "TICKET PUNCH", "STACK, THEN CASH", "CASH IN", Ray, 18.0, 1, 0.006, 45.0, 0.24, 1.2, 2.0;
    Thresher: "THRESHER", "SPINS UP HOT", "VENT STEAM", Ray, 9.0, 1, 0.035, 35.0, 0.11, 2.0, 2.0;
    Drill: "STEAM DRILL", "BORE THROUGH PLATE", "LUNGE", Cone, 15.0, 1, 0.0, 4.2, 0.1, 2.0, 1.0;
    Doorknocker: "DOORKNOCKER", "THROWS YOU BOTH", "BOTH BARRELS", Ray, 14.0, 8, 0.13, 16.0, 1.1, 3.0, 4.0;
    Fan: "SHRAPNEL FAN", "CUT A WIDE LINE", "FULL CIRCLE", Ray, 9.0, 14, 0.3, 18.0, 0.9, 4.0, 1.5;
    Bellows: "FROST BELLOWS", "FREEZE, THEN BREAK", "SHATTER", Cone, 4.0, 1, 0.0, 8.0, 0.1, 2.5, 0.3;
    Hopper: "GIB HOPPER", "FEEDS ON THE FALLEN", "SPEW", Shot, 40.0, 1, 0.02, 35.0, 0.5, 2.5, 6.0;
    Longnail: "LONGNAIL", "HOLD TO DRIVE IT HOME", "SIGHT", Ray, 70.0, 1, 0.0, 90.0, 0.9, 0.0, 14.0;
    Arbalest: "ARBALEST", "KILLS WITHOUT A SOUND", "PINNING BOLT", Shot, 95.0, 1, 0.0, 45.0, 1.1, 4.0, 8.0;
    Prism: "SPLIT PRISM", "FORKS ONTO THE MARKED", "MARK", Ray, 7.0, 1, 0.0, 30.0, 0.09, 0.4, 0.5;
    Stovepipe: "STOVEPIPE", "STEER THE ROCKET", "STEER", Shot, 90.0, 1, 0.0, 60.0, 1.3, 0.0, 10.0;
    Anvil: "ANVIL", "WEIGHT FROM ABOVE", "THREE IN A ROW", Shot, 100.0, 1, 0.0, 35.0, 1.4, 6.0, 12.0;
}

/// Kills that fill the Crucible.
pub const CRUCIBLE_CHARGE: u32 = 12;

impl Frame {
    /// The Precision types, whose head hits count double.
    pub fn is_precise(self) -> bool {
        matches!(
            self,
            Self::Lance | Self::Harpoon | Self::Longnail | Self::Arbalest | Self::Prism
        )
    }

    /// The types that build up power while the trigger is held.
    pub fn charges(self) -> bool {
        self == Self::Longnail
    }
}

macro_rules! parts {
    ($(#[$doc:meta])* $kind:ident { $($id:ident: $name:literal, $note:literal, $damage:literal, $cooldown:literal;)* }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
        pub enum $kind {
            $($id,)*
        }

        impl $kind {
            pub const ALL: &'static [Self] = &[$(Self::$id,)*];

            pub fn name(self) -> &'static str {
                match self { $(Self::$id => $name,)* }
            }

            /// What it changes, for the workbench.
            pub fn note(self) -> &'static str {
                match self { $(Self::$id => $note,)* }
            }

            /// How it scales damage and the time between shots.
            pub fn scale(self) -> (f32, f32) {
                match self { $(Self::$id => ($damage, $cooldown),)* }
            }
        }
    };
}

parts! {
    /// The front of the gun.
    Barrel {
        Long: "LONG", "REACHES FURTHER", 1.0, 1.0;
        Sawn: "SAWN", "HITS HARDER, SHORT AND WIDE", 1.2, 1.0;
        Split: "SPLIT", "TWO WEAKER LINES", 0.56, 1.0;
        Rifled: "RIFLED", "A LITTLE HARDER, A LITTLE SLOWER", 1.12, 1.07;
        Vented: "VENTED", "FASTER, SOFTER", 0.88, 0.85;
        Heavy: "HEAVY", "MUCH HARDER, MUCH SLOWER", 1.28, 1.24;
        Crooked: "CROOKED", "SHOTS BEND TOWARD ENEMIES", 0.92, 1.0;
        Choked: "CHOKED", "TIGHT AND TRUE", 0.95, 1.0;
    }
}

parts! {
    /// What works it.
    Action {
        Quick: "QUICK", "FASTER, SOFTER", 0.82, 0.8;
        Weighted: "WEIGHTED", "SLOWER, HARDER", 1.3, 1.3;
        Burst: "BURST", "THREE AT A TIME", 0.9, 2.7;
        WindUp: "WIND-UP", "SPEEDS UP WHILE HELD", 0.95, 1.0;
        Hair: "HAIR-TRIGGER", "FAST AND LOOSE", 0.95, 0.9;
        Pressure: "PRESSURE", "HOLD, THEN LET GO", 1.0, 1.0;
        Alternating: "ALTERNATING", "EVERY SECOND SHOT IS HEAVY", 1.0, 1.0;
        KillFed: "KILL-FED", "KILLS RESET IT", 0.92, 1.0;
    }
}

parts! {
    /// What it hurts with.
    Core {
        Plain: "PLAIN", "NOTHING ADDED", 1.0, 1.0;
        Burning: "BURNING", "SETS THEM ALIGHT", 0.88, 1.0;
        Shock: "SHOCK", "SOMETIMES STUNS", 0.95, 1.0;
        Bile: "BILE", "THEY TAKE MORE DAMAGE", 0.86, 1.0;
        Magnetic: "MAGNETIC", "PULLS THEM TOGETHER", 0.96, 1.0;
        Cold: "COLD", "SLOWS THEM", 0.92, 1.0;
        Blast: "BLAST", "SPLASHES NEARBY", 0.85, 1.0;
        Blood: "BLOOD", "KILLS HEAL MORE", 0.95, 1.0;
    }
}

macro_rules! twists {
    ($($id:ident: $name:literal, $note:literal;)*) => {
        /// The rule a gun breaks.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
        pub enum Twist {
            $($id,)*
        }

        impl Twist {
            pub const ALL: &'static [Self] = &[$(Self::$id,)*];

            pub fn name(self) -> &'static str {
                match self { $(Self::$id => $name,)* }
            }

            pub fn note(self) -> &'static str {
                match self { $(Self::$id => $note,)* }
            }
        }
    };
}

twists! {
    FinalWord: "FINAL WORD", "EVERY FIFTH SHOT EXPLODES";
    SlagWake: "SLAG WAKE", "KILLS LEAVE BURNING SLAG";
    Airborne: "SKYFALL", "DOUBLE DAMAGE IN THE AIR, AND IT KICKS";
    Patience: "PATIENCE", "MISSES FEED THE NEXT HIT";
    BashReload: "HAMMERHAND", "BASHING READIES THE SECONDARY";
    Executioner: "EXECUTIONER", "DOUBLE AGAINST THE RECOVERING";
    Opener: "FIRST BLOOD", "HARDER AGAINST THE UNHURT";
    LastStand: "LAST STAND", "HARDER WHEN YOU ARE DYING";
    Vampire: "LEECHING", "OVERKILL HEALS";
    Echo: "ECHO", "EVERY FOURTH HIT LANDS TWICE";
    Ricochet: "RICOCHET", "SHOTS BOUNCE ONCE MORE";
    Splinter: "SPLINTER", "KILLS THROW SHRAPNEL";
    Stutter: "STUTTER", "EVERY TENTH SHOT COMES IN THREE";
    Momentum: "MOMENTUM", "SPEED IS DAMAGE";
    Slider: "SKIDFIRE", "FIRES FASTER WHILE SLIDING";
    Greed: "GREED", "KILLS HASTEN THE SECONDARY";
    Magpie: "MAGPIE", "KILLS HASTEN THE NEXT SHOT";
    Thunder: "THUNDERCLAP", "KILLS STUN THE CROWD";
    Wardbreaker: "WARDBREAKER", "IGNORES WARDS, SHIELDS AND PLATE";
    Gravedigger: "GRAVEDIGGER", "NOTHING IT KILLS GETS UP";
    Shared: "SHARED PAIN", "HITS SPILL ONTO THE PINNED";
    Marker: "MARKED", "THE LAST ONE HIT TAKES MORE";
    Crowd: "CROWDBREAKER", "HARDER THE MORE THERE ARE";
    Longshot: "LONG SHOT", "HARDER THE FURTHER AWAY";
}

/// The highest mark a gun can carry.
pub const MARKS: u8 = 5;

/// One weapon.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Gun {
    pub frame: Frame,
    pub barrel: Option<Barrel>,
    pub action: Option<Action>,
    pub core: Option<Core>,
    pub twist: Option<Twist>,
    pub sight: Option<Sight>,
    pub stock: Option<Stock>,
    #[serde(rename = "quality")]
    pub rarity: Rarity,
    /// 1 to 5; each adds a little damage.
    pub mark: u8,
    /// Which of the named guns this is.
    pub named: Option<u8>,
    /// The drawback it carries for its extra bite.
    #[serde(default)]
    pub curse: Option<Curse>,
    /// Picks the nickname.
    pub tag: u16,
}

/// A gun with a name of its own.
pub struct Named {
    pub name: &'static str,
    pub frame: Frame,
    pub barrel: Barrel,
    pub action: Action,
    pub core: Core,
    pub twist: Twist,
}

macro_rules! named {
    ($($name:literal: $frame:ident, $barrel:ident, $action:ident, $core:ident, $twist:ident;)*) => {
        pub const NAMED: &[Named] = &[$(Named {
            name: $name,
            frame: Frame::$frame,
            barrel: Barrel::$barrel,
            action: Action::$action,
            core: Core::$core,
            twist: Twist::$twist,
        },)*];
    };
}

named! {
    "WIDOW'S TAX": Riveter, Crooked, WindUp, Burning, Magpie;
    "THE LONG SILENCE": Lance, Long, Pressure, Cold, Longshot;
    "SUNDAY ROAST": Boiler, Sawn, Alternating, Burning, SlagWake;
    "OLD RELIABLE": Stub, Rifled, KillFed, Plain, Executioner;
    "NAIL CHOIR": Spiker, Split, Burst, Bile, Shared;
    "BIG MOTHER": Mortar, Heavy, Weighted, Bile, Crowd;
    "THE BARBER": Ripsaw, Sawn, Quick, Blood, Ricochet;
    "STORMWIFE": ArcCoil, Vented, Quick, Shock, Thunder;
    "UNDERTAKER": Ram, Heavy, Weighted, Blood, Gravedigger;
    "BAPTISM": Furnace, Long, Quick, Cold, Splinter;
    "CURFEW": Toll, Long, Weighted, Shock, Marker;
    "LAST PSALM": Choir, Split, KillFed, Blood, Greed;
}

/// Uniques past the first twelve, whose parts are rolled from their place in
/// the list.
const MORE: [(&str, Frame); 48] = [
    ("GLASSMOUTH", Frame::Riveter),
    ("THE DEACON", Frame::Boiler),
    ("NIGHT SOIL", Frame::Spiker),
    ("HONEST JOHN", Frame::Stub),
    ("PALE ANSWER", Frame::Lance),
    ("THE AUNT", Frame::Mortar),
    ("GRAVE TITHE", Frame::Harpoon),
    ("CINDERELLA", Frame::Furnace),
    ("THE MAGPIE KING", Frame::Lodestone),
    ("SECOND WIFE", Frame::Limpet),
    ("MATINS", Frame::Toll),
    ("THE CONGREGATION", Frame::Choir),
    ("SUNDERING", Frame::Crucible),
    ("BOTH BARRELS", Frame::Twinspit),
    ("LANTERN JACK", Frame::Flare),
    ("THE MAGISTRATE", Frame::Coachlock),
    ("FARE DODGER", Frame::Punch),
    ("HARVEST HOME", Frame::Thresher),
    ("TOOTH PULLER", Frame::Drill),
    ("BAILIFF", Frame::Doorknocker),
    ("PEACOCK", Frame::Fan),
    ("OLD WINTER", Frame::Bellows),
    ("GLUTTON'S GUT", Frame::Hopper),
    ("THE SURVEYOR", Frame::Longnail),
    ("CHURCH MOUSE", Frame::Arbalest),
    ("STAINED GLASS", Frame::Prism),
    ("CHIMNEY SWEEP", Frame::Stovepipe),
    ("LAST STRAW", Frame::Anvil),
    ("SAINT ELMO", Frame::ArcCoil),
    ("MILLSTONE", Frame::Ripsaw),
    ("PILE DRIVER", Frame::Ram),
    ("WIDOWMAKER", Frame::Boiler),
    ("THE HERON", Frame::Lance),
    ("DOG'S DINNER", Frame::Riveter),
    ("PRAYER WHEEL", Frame::Thresher),
    ("NUMBER NINE", Frame::Coachlock),
    ("BRIAR", Frame::Spiker),
    ("THE BEADLE", Frame::Stub),
    ("SCOLD'S BRIDLE", Frame::Harpoon),
    ("FAT TUESDAY", Frame::Mortar),
    ("ASH WEDNESDAY", Frame::Furnace),
    ("JUDGEMENT", Frame::Anvil),
    ("THE COMET", Frame::Stovepipe),
    ("MORNING STAR", Frame::Prism),
    ("QUIET MARY", Frame::Arbalest),
    ("THE MENAGERIE", Frame::Hopper),
    ("GALLOW'S HUMOUR", Frame::Punch),
    ("THE DROWNING", Frame::Bellows),
];

/// What each unique breaks. The last twenty break two rules and are mythical.
const POWERS: [(Power, Option<Power>); 60] = [
    (Power::Leeching, None),
    (Power::Kindling, None),
    (Power::Frostbite, None),
    (Power::Concussive, None),
    (Power::Shoving, None),
    (Power::Branding, None),
    (Power::Arcing, None),
    (Power::Executioner, None),
    (Power::Giantslayer, None),
    (Power::FirstBlood, None),
    (Power::Desperate, None),
    (Power::Skyborne, None),
    (Power::Running, None),
    (Power::Bursting, None),
    (Power::Plating, None),
    (Power::Quickening, None),
    (Power::Thrifty, None),
    (Power::Echoing, None),
    (Power::Bounty, None),
    (Power::Intimate, None),
    (Power::Leeching, None),
    (Power::Kindling, None),
    (Power::Frostbite, None),
    (Power::Concussive, None),
    (Power::Shoving, None),
    (Power::Branding, None),
    (Power::Arcing, None),
    (Power::Executioner, None),
    (Power::Giantslayer, None),
    (Power::FirstBlood, None),
    (Power::Desperate, None),
    (Power::Skyborne, None),
    (Power::Running, None),
    (Power::Bursting, None),
    (Power::Plating, None),
    (Power::Quickening, None),
    (Power::Thrifty, None),
    (Power::Echoing, None),
    (Power::Bounty, None),
    (Power::Intimate, None),
    (Power::Leeching, Some(Power::Concussive)),
    (Power::Kindling, Some(Power::Desperate)),
    (Power::Frostbite, Some(Power::Echoing)),
    (Power::Concussive, Some(Power::Shoving)),
    (Power::Shoving, Some(Power::Skyborne)),
    (Power::Branding, Some(Power::Bounty)),
    (Power::Arcing, Some(Power::Branding)),
    (Power::Executioner, Some(Power::Running)),
    (Power::Giantslayer, Some(Power::Intimate)),
    (Power::FirstBlood, Some(Power::Arcing)),
    (Power::Desperate, Some(Power::Bursting)),
    (Power::Skyborne, Some(Power::Leeching)),
    (Power::Running, Some(Power::Executioner)),
    (Power::Bursting, Some(Power::Plating)),
    (Power::Plating, Some(Power::Kindling)),
    (Power::Quickening, Some(Power::Giantslayer)),
    (Power::Thrifty, Some(Power::Quickening)),
    (Power::Echoing, Some(Power::Frostbite)),
    (Power::Bounty, Some(Power::FirstBlood)),
    (Power::Intimate, Some(Power::Thrifty)),
];

/// How many guns have names of their own.
pub const UNIQUES: usize = 60;

/// The name of a unique.
pub fn unique_name(index: usize) -> &'static str {
    let index = index % UNIQUES;
    match NAMED.get(index) {
        Some(named) => named.name,
        None => MORE[index - NAMED.len()].0,
    }
}

const NICKNAMES: [&str; 16] = [
    "GRUDGE",
    "TITHE",
    "SERMON",
    "ROT",
    "CLEAVER",
    "WARDEN'S DUE",
    "SOOT",
    "MERCY",
    "HOLLOW",
    "PENANCE",
    "GALLOWS",
    "EMBER",
    "KNELL",
    "SCRAPPER",
    "VIGIL",
    "MAW",
];

impl Gun {
    /// An unadorned gun of a type.
    pub fn plain(frame: Frame) -> Self {
        Self {
            frame,
            mark: 1,
            ..Self::default()
        }
    }

    pub fn named(index: usize, mark: u8) -> Self {
        let index = index % UNIQUES;
        let rarity = if POWERS[index].1.is_some() {
            Rarity::Mythical
        } else {
            Rarity::Legendary
        };
        if index >= NAMED.len() {
            let mut rng = Rng::with_seed(index as u64 * 7919 + 11);
            let frame = MORE[index - NAMED.len()].1;
            return Self {
                rarity,
                named: Some(index as u8),
                tag: index as u16,
                ..Self::roll(&mut rng, frame, Rarity::Rare, mark)
            };
        }
        let n = &NAMED[index];
        Self {
            frame: n.frame,
            barrel: Some(n.barrel),
            action: Some(n.action),
            core: Some(n.core),
            twist: Some(n.twist),
            sight: None,
            stock: None,
            rarity,
            mark: mark.clamp(1, MARKS),
            named: Some(index as u8),
            curse: None,
            tag: index as u16,
        }
    }

    /// A random gun of a grade. Legendary guns and better have names of their
    /// own and ignore `frame`.
    pub fn roll(rng: &mut Rng, frame: Frame, rarity: Rarity, mark: u8) -> Self {
        if rarity >= Rarity::Legendary {
            return Self::named(rng.usize(..UNIQUES), mark);
        }
        let mut gun = Self {
            frame,
            rarity,
            mark: mark.clamp(1, MARKS),
            tag: rng.u16(1..),
            ..Self::default()
        };
        // Grades above the lowest come with some of their slots filled.
        let count = match rarity {
            Rarity::Trash => 0,
            Rarity::Common => rng.usize(..2),
            Rarity::Uncommon => 1 + rng.usize(..2),
            Rarity::Rare => 2 + rng.usize(..2),
            _ => 3 + rng.usize(..2),
        };
        let mut slots = [
            Slot::Barrel,
            Slot::Sight,
            Slot::Stock,
            Slot::Action,
            Slot::Core,
        ];
        rng.shuffle(&mut slots);
        // Epic work always breaks a rule.
        if rarity == Rarity::Epic {
            gun.twist = Some(*pick(rng, Twist::ALL, |&t| fits_twist(frame, t)));
            if rng.u32(..100) < 25 {
                gun.curse = Some(Curse::ALL[rng.usize(..Curse::ALL.len())]);
            }
        }
        let all = Piece::all();
        for slot in slots {
            if gun.fitted() >= count.max(usize::from(gun.twist.is_some())) {
                break;
            }
            let pool: Vec<Piece> = all
                .iter()
                .copied()
                .filter(|p| p.slot() == slot && p.fits(frame))
                .collect();
            if !pool.is_empty() {
                gun.set(slot, Some(pool[rng.usize(..pool.len())]));
            }
        }
        gun
    }

    /// The rules this gun breaks.
    pub fn powers(self) -> impl Iterator<Item = Power> {
        let pair = self.named.map(|i| POWERS[usize::from(i) % UNIQUES]);
        pair.into_iter()
            .flat_map(|(first, second)| [Some(first), second])
            .flatten()
    }

    /// The part in a slot.
    pub fn part(&self, slot: Slot) -> Option<Piece> {
        match slot {
            Slot::Barrel => self.barrel.map(Piece::Barrel),
            Slot::Sight => self.sight.map(Piece::Sight),
            Slot::Stock => self.stock.map(Piece::Stock),
            Slot::Action => self.action.map(Piece::Action),
            Slot::Core => self.core.filter(|&c| c != Core::Plain).map(Piece::Core),
            Slot::Twist => self.twist.map(Piece::Twist),
        }
    }

    /// Puts a part of the right kind in a slot, or empties it.
    pub fn set(&mut self, slot: Slot, piece: Option<Piece>) {
        match slot {
            Slot::Barrel => self.barrel = None,
            Slot::Sight => self.sight = None,
            Slot::Stock => self.stock = None,
            Slot::Action => self.action = None,
            Slot::Core => self.core = None,
            Slot::Twist => self.twist = None,
        }
        match piece.filter(|p| p.slot() == slot) {
            Some(Piece::Barrel(p)) => self.barrel = Some(p),
            Some(Piece::Sight(p)) => self.sight = Some(p),
            Some(Piece::Stock(p)) => self.stock = Some(p),
            Some(Piece::Action(p)) => self.action = Some(p),
            Some(Piece::Core(p)) => self.core = Some(p),
            Some(Piece::Twist(p)) => self.twist = Some(p),
            None => {}
        }
    }

    /// How many slots hold something.
    pub fn fitted(&self) -> usize {
        Slot::ALL
            .iter()
            .filter(|&&s| self.part(s).is_some())
            .count()
    }

    /// The one stat a Trash weapon is bad at.
    pub fn flaw(&self) -> Option<Stat> {
        (self.rarity == Rarity::Trash).then(|| Stat::ALL[usize::from(self.tag) % Stat::ALL.len()])
    }

    /// Where this copy sits in its type's band, from -1 to 1. An untagged gun
    /// is dead centre.
    fn luck(&self, stat: Stat) -> f32 {
        if self.tag == 0 {
            return 0.0;
        }
        let mixed = (u32::from(self.tag) << 3 | stat as u32).wrapping_mul(0x9E37_79B1);
        (mixed >> 16) as f32 / 32767.5 - 1.0
    }

    /// Multiplier on a stat from this copy, its grade, sight and stock.
    pub fn factor(&self, stat: Stat) -> f32 {
        let mut factor = 1.0 + stat.band() * self.luck(stat);
        if self.flaw() == Some(stat) {
            factor *= if stat == Stat::Damage { 0.97 } else { 0.75 };
        }
        if stat == Stat::Damage {
            factor *= self.rarity.power();
        }
        factor
            * self.sight.map_or(1.0, |p| p.factor(stat))
            * self.stock.map_or(1.0, |p| p.factor(stat))
    }

    /// The six stats as bars from 0 to 1, comparable between types.
    pub fn bars(&self) -> [f32; 6] {
        let spec = self.frame.spec();
        let (stability, handling) = match spec.cooldown {
            c if c < 0.2 => (0.7, 0.6),
            c if c < 0.6 => (0.6, 0.7),
            c if c < 1.0 => (0.4, 0.5),
            _ => (0.3, 0.35),
        };
        let per_shot = self.damage() * self.pellets() as f32;
        [
            (per_shot / 8.0).ln() / (250.0_f32 / 8.0).ln(),
            (2.2 / self.cooldown()).ln() / (2.2_f32 / 0.08).ln(),
            (self.range() / 2.0).ln() / (100.0_f32 / 2.0).ln(),
            1.0 - self.spread() * 6.0,
            stability * self.factor(Stat::Stability),
            handling * self.factor(Stat::Handling),
        ]
        .map(|v| v.clamp(0.05, 1.0))
    }

    /// Multiplier on how hard it kicks.
    pub fn kick_scale(&self) -> f32 {
        1.0 / self.factor(Stat::Stability)
    }

    /// Seconds after drawing it before it can fire.
    pub fn swap_time(&self) -> f32 {
        0.22 / self.factor(Stat::Handling)
    }

    /// Whether every part is allowed on this type.
    pub fn is_legal(&self) -> bool {
        self.barrel.is_none_or(|b| fits_barrel(self.frame, b))
            && self.action.is_none_or(|a| fits_action(self.frame, a))
            && self.core.is_none_or(|c| fits_core(self.frame, c))
            && self.twist.is_none_or(|t| fits_twist(self.frame, t))
            && self.sight.is_none_or(|s| fits_sight(self.frame, s))
            && self.fitted() <= self.rarity.capacity()
    }

    /// Damage multiplier from parts and mark.
    pub fn damage_scale(&self) -> f32 {
        let mark = 1.0 + 0.06 * f32::from(self.mark.clamp(1, MARKS) - 1);
        mark * self.factor(Stat::Damage)
            * self.barrel.map_or(1.0, |p| p.scale().0)
            * self.action.map_or(1.0, |p| p.scale().0)
            * self.core.map_or(1.0, |p| p.scale().0)
    }

    /// Time between shots.
    pub fn cooldown(&self) -> f32 {
        self.frame.spec().cooldown
            * self.barrel.map_or(1.0, |p| p.scale().1)
            * self.action.map_or(1.0, |p| p.scale().1)
            / self.factor(Stat::Rate)
    }

    /// Damage of one pellet or projectile.
    pub fn damage(&self) -> f32 {
        self.frame.spec().damage * self.damage_scale()
    }

    /// Lines or projectiles in one shot.
    pub fn pellets(&self) -> u32 {
        let base = self.frame.spec().pellets;
        if self.barrel == Some(Barrel::Split) {
            base * 2
        } else {
            base
        }
    }

    pub fn spread(&self) -> f32 {
        let mut spread = self.frame.spec().spread;
        match self.barrel {
            Some(Barrel::Sawn) => spread = spread * 1.8 + 0.01,
            Some(Barrel::Choked) => spread *= 0.4,
            Some(Barrel::Long) => spread *= 0.6,
            Some(Barrel::Split) => spread += 0.03,
            _ => {}
        }
        if self.action == Some(Action::Hair) {
            spread = spread * 1.3 + 0.008;
        }
        spread / self.factor(Stat::Accuracy)
    }

    pub fn range(&self) -> f32 {
        self.frame.spec().range
            * self.factor(Stat::Range)
            * match self.barrel {
                Some(Barrel::Long) => 1.4,
                Some(Barrel::Sawn) => 0.65,
                _ => 1.0,
            }
    }

    /// Damage a second against one target with every shot landing, before
    /// what a twist or core adds on top.
    pub fn sustained(&self) -> f32 {
        let lines = self.pellets() as f32;
        // Alternating averages out; a burst is three rounds per trigger.
        let rounds = if self.action == Some(Action::Burst) {
            3.0
        } else {
            1.0
        };
        self.damage() * lines * rounds / self.cooldown()
    }

    /// The name as shown: parts first, then what it is.
    pub fn name(&self) -> String {
        if let Some(index) = self.named {
            return unique_name(usize::from(index)).to_string();
        }
        let mut words: Vec<&str> = Vec::new();
        words.extend(self.barrel.map(Barrel::name));
        words.extend(self.core.filter(|&c| c != Core::Plain).map(Core::name));
        words.extend(self.action.filter(|_| words.len() < 2).map(Action::name));
        words.push(self.frame.spec().name);
        let mut name = words.join(" ");
        if let Some(curse) = self.curse {
            name = format!("{} {name}", curse.name());
        }
        if self.twist.is_some() {
            name.push_str(" '");
            name.push_str(NICKNAMES[usize::from(self.tag) % NICKNAMES.len()]);
            name.push('\'');
        }
        name
    }

    /// What breaking it up is worth.
    pub fn worth(&self) -> u32 {
        (10 << self.rarity as u32) * u32::from(self.mark.max(1))
    }
}

/// A uniformly random member of `all` that passes.
fn pick<'a, T>(rng: &mut Rng, all: &'a [T], fits: impl Fn(&T) -> bool) -> &'a T {
    let pool: Vec<&T> = all.iter().filter(|t| fits(t)).collect();
    pool[rng.usize(..pool.len())]
}

pub fn fits_barrel(frame: Frame, barrel: Barrel) -> bool {
    use Delivery::*;
    let delivery = frame.spec().delivery;
    match barrel {
        Barrel::Split => matches!(delivery, Ray | Shot) && frame != Frame::Crucible,
        Barrel::Crooked => delivery == Shot || delivery == Ray,
        // There is no spread to tighten on a dead-true type.
        Barrel::Choked => delivery == Ray && frame.spec().spread > 0.0,
        Barrel::Sawn => frame != Frame::Lance,
        _ => true,
    }
}

pub fn fits_action(frame: Frame, action: Action) -> bool {
    match action {
        // The Crucible only fires when full, so rhythm parts do nothing for it.
        _ if frame == Frame::Crucible => matches!(action, Action::Weighted | Action::Quick),
        Action::Burst => !matches!(frame.spec().delivery, Delivery::Cone) && frame != Frame::Lance,
        Action::WindUp => frame.spec().cooldown < 0.5,
        Action::Pressure => frame.spec().cooldown >= 0.3 && !frame.charges(),
        _ => true,
    }
}

pub fn fits_core(frame: Frame, core: Core) -> bool {
    match core {
        Core::Blast => !matches!(frame, Frame::Mortar | Frame::Limpet | Frame::Furnace),
        Core::Burning => !matches!(frame, Frame::Furnace | Frame::Crucible | Frame::Mortar),
        _ => true,
    }
}

pub fn fits_twist(frame: Frame, twist: Twist) -> bool {
    let delivery = frame.spec().delivery;
    match twist {
        Twist::Ricochet => matches!(delivery, Delivery::Ray | Delivery::Shot),
        Twist::BashReload => frame.spec().secondary_cooldown >= 1.0,
        // Held triggers have no tenth shot to speak of.
        Twist::Stutter => !frame.charges(),
        Twist::Greed => frame.spec().secondary_cooldown >= 1.0,
        Twist::Longshot => frame.spec().range >= 15.0,
        Twist::Patience => delivery != Delivery::Cone,
        _ => true,
    }
}
