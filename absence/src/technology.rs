use crate::sim::{Game, Resource};
use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Branch {
    Logistics,
    Power,
    Precision,
    Exploration,
}
impl Branch {
    pub fn name(self) -> &'static str {
        match self {
            Self::Logistics => "Logistics Engineering",
            Self::Power => "Power Engineering",
            Self::Precision => "Precision Industry",
            Self::Exploration => "Fracture Research",
        }
    }
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Research {
    pub logistics: bool,
    pub power: bool,
    pub precision: bool,
    pub exploration: bool,
}
impl Research {
    pub fn has(&self, b: Branch) -> bool {
        match b {
            Branch::Logistics => self.logistics,
            Branch::Power => self.power,
            Branch::Precision => self.precision,
            Branch::Exploration => self.exploration,
        }
    }
}
impl Game {
    pub fn research_requirement(&self, branch: Branch) -> String {
        match branch{Branch::Logistics=>"Electronics + 10 industrial Conductors. Unlocks Underground Conveyors.".into(),Branch::Power=>"Electronics + 4 industrial Circuits. Unlocks local grids, Batteries and Switches.".into(),Branch::Precision=>"Interconnection + 12 industrial Circuits. Opens Cryosphere and cryogenic production.".into(),Branch::Exploration=>"Interconnection + 40 actual Portal deliveries. Opens Fracture and resonant production.".into()}
    }
    pub fn discover(&mut self, branch: Branch) -> Result<String, String> {
        if self.research.has(branch) {
            return Err("This research is already discovered".into());
        }
        let total = |r| {
            self.worlds
                .iter()
                .map(|w| w.produced.get(r))
                .fold(0, u32::saturating_add)
        };
        let ready = match branch {
            Branch::Logistics => self.electronics && total(Resource::Conductor) >= 10,
            Branch::Power => self.electronics && total(Resource::Circuit) >= 4,
            Branch::Precision => self.portals && total(Resource::Circuit) >= 12,
            Branch::Exploration => self.portals && self.delivered >= 40,
        };
        if !ready {
            return Err(self.research_requirement(branch));
        }
        match branch {
            Branch::Logistics => self.research.logistics = true,
            Branch::Power => self.research.power = true,
            Branch::Precision => {
                self.research.precision = true;
                self.worlds[2].unlocked = true;
                self.event(
                    "Cryosphere signal resolved. Precision industry can cross into the cold.",
                );
            }
            Branch::Exploration => {
                self.research.exploration = true;
                self.worlds[3].unlocked = true;
                self.event("Fracture signal resolved. Geometry is broken; its Portals answer unusually quickly.");
            }
        }
        self.event(format!("Discovered: {}.", branch.name()));
        Ok(format!("{} discovered", branch.name()))
    }
}
