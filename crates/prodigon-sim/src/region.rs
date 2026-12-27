//! The places a mission can be set.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Region {
    #[default]
    Foundry,
    Pumpworks,
    ColdStore,
    Undercroft,
    Cathedral,
    AshFields,
    Hospital,
}

impl Region {
    pub const ALL: [Self; 7] = [
        Self::Foundry,
        Self::Pumpworks,
        Self::ColdStore,
        Self::Undercroft,
        Self::Cathedral,
        Self::AshFields,
        Self::Hospital,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Foundry => "FOUNDRY",
            Self::Pumpworks => "PUMPWORKS",
            Self::ColdStore => "COLD STORE",
            Self::Undercroft => "UNDERCROFT",
            Self::Cathedral => "CATHEDRAL",
            Self::AshFields => "ASH FIELDS",
            Self::Hospital => "WARD HOUSE",
        }
    }
}
