//! What a weapon is: one of sixteen types, up to three parts and a twist. All
//! of it is plain data, so a gun can be saved exactly as it was found.

use fastrand::Rng;
use serde::{Deserialize, Serialize};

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
}

/// Kills that fill the Crucible.
pub const CRUCIBLE_CHARGE: u32 = 12;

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

/// How much behaviour a gun has.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Quality {
    #[default]
    Plain,
    Worked,
    Forged,
    Cursed,
    Named,
}

impl Quality {
    pub fn name(self) -> &'static str {
        match self {
            Self::Plain => "PLAIN",
            Self::Worked => "WORKED",
            Self::Forged => "FORGED",
            Self::Cursed => "CURSED IRON",
            Self::Named => "NAMED",
        }
    }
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
    pub quality: Quality,
    /// 1 to 5; each adds a little damage.
    pub mark: u8,
    /// Which of the named guns this is.
    pub named: Option<u8>,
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
        let n = &NAMED[index % NAMED.len()];
        Self {
            frame: n.frame,
            barrel: Some(n.barrel),
            action: Some(n.action),
            core: Some(n.core),
            twist: Some(n.twist),
            quality: Quality::Named,
            mark: mark.clamp(1, MARKS),
            named: Some((index % NAMED.len()) as u8),
            tag: index as u16,
        }
    }

    /// A random gun of a quality. Named guns ignore `frame`.
    pub fn roll(rng: &mut Rng, frame: Frame, quality: Quality, mark: u8) -> Self {
        if quality == Quality::Named {
            return Self::named(rng.usize(..NAMED.len()), mark);
        }
        let mut gun = Self {
            frame,
            quality,
            mark: mark.clamp(1, MARKS),
            tag: rng.u16(..),
            ..Self::default()
        };
        let barrel = *pick(rng, Barrel::ALL, |&b| fits_barrel(frame, b));
        let action = *pick(rng, Action::ALL, |&a| fits_action(frame, a));
        // A plain core is the absence of one.
        let core = *pick(rng, &Core::ALL[1..], |&c| fits_core(frame, c));
        match quality {
            Quality::Worked => match rng.u8(..3) {
                0 => gun.barrel = Some(barrel),
                1 => gun.action = Some(action),
                _ => gun.core = Some(core),
            },
            Quality::Forged | Quality::Cursed => {
                gun.barrel = Some(barrel);
                gun.action = Some(action);
                gun.core = Some(core);
            }
            _ => {}
        }
        if quality == Quality::Cursed {
            gun.twist = Some(*pick(rng, Twist::ALL, |&t| fits_twist(frame, t)));
        }
        gun
    }

    /// Whether every part is allowed on this type.
    pub fn is_legal(&self) -> bool {
        self.barrel.is_none_or(|b| fits_barrel(self.frame, b))
            && self.action.is_none_or(|a| fits_action(self.frame, a))
            && self.core.is_none_or(|c| fits_core(self.frame, c))
            && self.twist.is_none_or(|t| fits_twist(self.frame, t))
    }

    /// Damage multiplier from parts and mark.
    pub fn damage_scale(&self) -> f32 {
        let mark = 1.0 + 0.06 * f32::from(self.mark.clamp(1, MARKS) - 1);
        mark * self.barrel.map_or(1.0, |p| p.scale().0)
            * self.action.map_or(1.0, |p| p.scale().0)
            * self.core.map_or(1.0, |p| p.scale().0)
    }

    /// Time between shots.
    pub fn cooldown(&self) -> f32 {
        self.frame.spec().cooldown
            * self.barrel.map_or(1.0, |p| p.scale().1)
            * self.action.map_or(1.0, |p| p.scale().1)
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
        spread
    }

    pub fn range(&self) -> f32 {
        self.frame.spec().range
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
            return NAMED[usize::from(index) % NAMED.len()].name.to_string();
        }
        let mut words: Vec<&str> = Vec::new();
        words.extend(self.barrel.map(Barrel::name));
        words.extend(self.core.filter(|&c| c != Core::Plain).map(Core::name));
        words.extend(self.action.filter(|_| words.len() < 2).map(Action::name));
        words.push(self.frame.spec().name);
        let mut name = words.join(" ");
        if self.twist.is_some() {
            name.push_str(" '");
            name.push_str(NICKNAMES[usize::from(self.tag) % NICKNAMES.len()]);
            name.push('\'');
        }
        name
    }

    /// What breaking it up is worth.
    pub fn scrap(&self) -> u32 {
        (4 + 6 * self.quality as u32) * u32::from(self.mark.max(1))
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
        Barrel::Choked => delivery == Ray,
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
        Action::Pressure => frame.spec().cooldown >= 0.3,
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
        Twist::Greed => frame.spec().secondary_cooldown >= 1.0,
        Twist::Longshot => frame.spec().range >= 15.0,
        Twist::Patience => delivery != Delivery::Cone,
        _ => true,
    }
}
