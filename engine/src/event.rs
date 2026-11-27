use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LifeEvent {
    Illness,
    Apprenticeship,
    Graduation,
    Marriage,
    FamilyDebt,
    MagicEncounter,
}

impl LifeEvent {
    pub fn id(self) -> &'static str {
        match self {
            LifeEvent::Illness => "illness",
            LifeEvent::Apprenticeship => "apprenticeship",
            LifeEvent::Graduation => "graduation",
            LifeEvent::Marriage => "marriage",
            LifeEvent::FamilyDebt => "family_debt",
            LifeEvent::MagicEncounter => "magic_encounter",
        }
    }
}
