//! What is carried besides guns: one melee weapon and one kind of grenade.

use serde::{Deserialize, Serialize};

macro_rules! melee {
    ($($id:ident: $name:literal, $note:literal, $damage:literal, $cooldown:literal,
       $range:literal, $force:literal, $price:literal;)*) => {
        /// A melee weapon.
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
        pub enum Melee {
            #[default]
            $($id,)*
        }

        /// The fixed numbers of a melee weapon.
        pub struct MeleeSpec {
            pub name: &'static str,
            /// What its third blow does.
            pub note: &'static str,
            pub damage: f32,
            pub cooldown: f32,
            pub range: f32,
            /// Knockback; a negative one pulls.
            pub force: f32,
            pub price: u32,
        }

        impl Melee {
            pub const ALL: &'static [Self] = &[$(Self::$id,)*];

            pub fn spec(self) -> &'static MeleeSpec {
                match self {
                    $(Self::$id => &MeleeSpec {
                        name: $name,
                        note: $note,
                        damage: $damage,
                        cooldown: $cooldown,
                        range: $range,
                        force: $force,
                        price: $price,
                    },)*
                }
            }
        }
    };
}

melee! {
    Fists: "FISTS", "THE THIRD BLOW THROWS THEM", 45.0, 0.6, 2.4, 14.0, 0;
    Hammer: "HAMMER", "THE THIRD SHAKES THE FLOOR", 85.0, 0.95, 2.6, 26.0, 300;
    Cleaver: "CLEAVER", "THE THIRD CUTS THREE TIMES AS DEEP", 65.0, 0.65, 2.6, 8.0, 300;
    Pike: "SHOCK PIKE", "THE THIRD STUNS", 40.0, 0.55, 3.4, 10.0, 260;
    Hook: "CHAIN HOOK", "DRAGS THEM TO YOU", 30.0, 0.8, 6.0, -14.0, 260;
}

/// Seconds a combo waits for the next blow.
pub const COMBO_TIME: f32 = 1.2;

macro_rules! grenades {
    ($($id:ident: $name:literal, $note:literal, $cooldown:literal, $price:literal;)*) => {
        /// A kind of grenade.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
        pub enum Nade {
            $($id,)*
        }

        impl Nade {
            pub const ALL: &'static [Self] = &[$(Self::$id,)*];

            pub fn name(self) -> &'static str {
                match self { $(Self::$id => $name,)* }
            }

            pub fn note(self) -> &'static str {
                match self { $(Self::$id => $note,)* }
            }

            /// Seconds before another can be thrown.
            pub fn cooldown(self) -> f32 {
                match self { $(Self::$id => $cooldown,)* }
            }

            pub fn price(self) -> u32 {
                match self { $(Self::$id => $price,)* }
            }
        }
    };
}

grenades! {
    Frag: "FRAG", "A PLAIN BLAST", 6.0, 150;
    Slag: "SLAG POT", "LEAVES THE FLOOR BURNING", 9.0, 180;
    Cold: "COLD FLASK", "FREEZES THEM WHERE THEY STAND", 10.0, 200;
    Web: "ARC WEB", "STUNS AND SHOCKS A GROUP", 10.0, 220;
    Vacuum: "VACUUM", "DRAGS THEM INTO ONE SPOT", 9.0, 200;
    Tar: "TAR JAR", "SLOWS AND SOFTENS THEM", 8.0, 160;
    Bell: "BELL", "BREAKS EVERY WIND-UP NEAR", 7.0, 180;
    Madness: "MADNESS", "THEY TURN ON EACH OTHER", 14.0, 260;
    Leech: "BLOODLETTER", "HEALS YOU BY WHAT IT CATCHES", 14.0, 260;
    Ward: "WARD", "STOPS SHOTS FOR A WHILE", 16.0, 240;
    Blink: "BLINK", "YOU ARRIVE WHERE IT LANDS", 6.0, 220;
    Parasite: "JARRED PARASITE", "ONE MONSTER TAKES YOUR SIDE", 20.0, 320;
}
