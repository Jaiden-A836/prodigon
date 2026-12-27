//! The four places a mission can be set.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Region {
    #[default]
    Foundry,
    Pumpworks,
    ColdStore,
    Undercroft,
}

impl Region {
    pub const ALL: [Self; 4] = [
        Self::Foundry,
        Self::Pumpworks,
        Self::ColdStore,
        Self::Undercroft,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Foundry => "FOUNDRY",
            Self::Pumpworks => "PUMPWORKS",
            Self::ColdStore => "COLD STORE",
            Self::Undercroft => "UNDERCROFT",
        }
    }
}
