use crate::{
    sim::{Game, Resource, SIZE},
    worldgen::noise,
};
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Goal {
    #[default]
    Supply,
    Throughput {
        per_minute: u32,
    },
    Efficiency {
        max_energy: u64,
    },
    Reliability,
    Compact {
        max_tiles: usize,
    },
    Logistics {
        sources: usize,
    },
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Checkpoint {
    pub initialized: bool,
    pub produced: u32,
    pub energy: u64,
    pub tick: u64,
    pub streak: u32,
    pub blocked: bool,
    pub imports: [u32; 4],
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Contract {
    pub title: String,
    pub world: usize,
    pub resource: Resource,
    pub amount: u32,
    pub supplied: u32,
    #[serde(default)]
    pub goal: Goal,
    #[serde(default)]
    pub checkpoint: Checkpoint,
}
impl Contract {
    pub fn complete(&self) -> bool {
        self.supplied >= self.amount
    }
    pub fn valid(&self) -> bool {
        self.world < 4
            && !self.title.is_empty()
            && self.title.len() <= 64
            && self.amount > 0
            && self.amount <= 500
            && self.supplied <= self.amount
            && self.checkpoint.streak <= 500
            && match self.goal {
                Goal::Supply => true,
                Goal::Throughput { per_minute } => {
                    per_minute > 0 && per_minute <= 6000 && self.amount.is_multiple_of(100)
                }
                Goal::Efficiency { max_energy } => max_energy > 0 && max_energy <= 1_000_000,
                Goal::Reliability => self.amount.is_multiple_of(100),
                Goal::Compact { max_tiles } => max_tiles > 0 && max_tiles <= SIZE * SIZE,
                Goal::Logistics { sources } => {
                    sources > 0 && sources <= 3 && self.amount.is_multiple_of(100)
                }
            }
    }
    pub fn requirement(&self) -> String {
        match self.goal {
            Goal::Supply => format!(
                "Consign {} {} from Storage or a Portal. Submitted goods are consumed.",
                self.amount,
                self.resource.name()
            ),
            Goal::Throughput { per_minute } => format!(
                "Maintain at least {per_minute} {}/min for {} active ticks. Every 100-tick window must qualify.",
                self.resource.name(),
                self.amount
            ),
            Goal::Efficiency { max_energy } => format!(
                "Produce {} {} using at most {max_energy} manufacturing energy. Over-budget attempts restart.",
                self.amount,
                self.resource.name()
            ),
            Goal::Reliability => format!(
                "Produce {} each 100-tick window for {} active ticks without power or output failures.",
                self.resource.name(),
                self.amount
            ),
            Goal::Compact { max_tiles } => format!(
                "Produce {} {} while all real structures in this world fit within {max_tiles} bounding tiles.",
                self.amount,
                self.resource.name()
            ),
            Goal::Logistics { sources } => format!(
                "Import {} from {sources} distinct worlds in every 100-tick window for {} active ticks.",
                self.resource.name(),
                self.amount
            ),
        }
    }
    pub fn progress_text(&self) -> String {
        let unit = if matches!(
            self.goal,
            Goal::Throughput { .. } | Goal::Reliability | Goal::Logistics { .. }
        ) {
            "active ticks"
        } else {
            self.resource.name()
        };
        format!("{} / {} {}", self.supplied, self.amount, unit)
    }
}
fn request(title: &str, world: usize, resource: Resource, amount: u32, goal: Goal) -> Contract {
    Contract {
        title: title.into(),
        world,
        resource,
        amount,
        supplied: 0,
        goal,
        checkpoint: Default::default(),
    }
}
pub fn contracts(seed: u64, round: u32) -> Vec<Contract> {
    let n = noise(seed ^ ((round as u64 + 1) * 0x51_67_aa));
    let first = (n % 2) as usize;
    let mut result = [
        (
            "Shelter lattice",
            first,
            if n & 4 == 0 {
                Resource::Alloy
            } else {
                Resource::Conductor
            },
            30 + (n % 21) as u32,
        ),
        (
            "Archive uplink",
            1 - first,
            Resource::Circuit,
            8 + ((n >> 12) % 9) as u32,
        ),
        (
            "Relay network",
            (n >> 30) as usize % 2,
            Resource::Conductor,
            32 + ((n >> 24) % 25) as u32,
        ),
    ]
    .into_iter()
    .map(|(title, w, r, base)| {
        request(
            title,
            w,
            r,
            base.saturating_add(round.saturating_mul(12)).min(500),
            Goal::Supply,
        )
    })
    .collect::<Vec<_>>();
    if round > 0 {
        result[0] = match round % 3 {
            1 => request(
                "Steady signal",
                first,
                Resource::Conductor,
                300,
                Goal::Throughput { per_minute: 24 },
            ),
            2 => request(
                "Reliable industry",
                first,
                Resource::Alloy,
                300,
                Goal::Reliability,
            ),
            _ => request(
                "Three-world relay",
                0,
                Resource::Alloy,
                300,
                Goal::Logistics { sources: 2 },
            ),
        };
        result[1] = if round.is_multiple_of(2) {
            request(
                "Small footprint",
                1 - first,
                Resource::Conductor,
                12,
                Goal::Compact { max_tiles: 36 },
            )
        } else {
            request(
                "Measured efficiency",
                0,
                Resource::Alloy,
                10,
                Goal::Efficiency { max_energy: 700 },
            )
        };
    }
    result
}
pub fn engineering_tasks(seed: u64) -> Vec<Contract> {
    let w = (noise(seed ^ 0x771a) % 2) as usize;
    vec![
        request(
            "Sustained conductors",
            w,
            Resource::Conductor,
            300,
            Goal::Throughput { per_minute: 24 },
        ),
        request(
            "Lean smelting",
            0,
            Resource::Alloy,
            10,
            Goal::Efficiency { max_energy: 700 },
        ),
        request(
            "Unbroken signal",
            1 - w,
            Resource::Alloy,
            300,
            Goal::Reliability,
        ),
        request(
            "Compact module",
            w,
            Resource::Conductor,
            12,
            Goal::Compact { max_tiles: 36 },
        ),
        request(
            "Connected worlds",
            0,
            Resource::Alloy,
            300,
            Goal::Logistics { sources: 2 },
        ),
    ]
}
impl Game {
    pub(crate) fn verify_commissions(&mut self, active: &[bool; 4]) {
        if self.lab || !self.objective_complete() {
            return;
        }
        let mut events = vec![];
        for c in self
            .contracts
            .iter_mut()
            .chain(self.engineering_tasks.iter_mut())
        {
            if c.complete() || c.goal == Goal::Supply || !active[c.world] {
                continue;
            }
            let w = &self.worlds[c.world];
            let produced = w.produced.get(c.resource);
            let energy = w.stats.production_energy[c.resource as usize];
            if !c.checkpoint.initialized {
                c.checkpoint = Checkpoint {
                    initialized: true,
                    produced,
                    energy,
                    tick: w.ticks,
                    imports: std::array::from_fn(|i| w.stats.import_sources[i].get(c.resource)),
                    ..Default::default()
                };
                continue;
            }
            c.checkpoint.blocked |= w.stats.blocked;
            match c.goal {
                Goal::Efficiency { max_energy } => {
                    let amount = produced.saturating_sub(c.checkpoint.produced);
                    if energy.saturating_sub(c.checkpoint.energy) > max_energy {
                        c.checkpoint.produced = produced;
                        c.checkpoint.energy = energy;
                        c.supplied = 0;
                    } else {
                        c.supplied = amount.min(c.amount);
                    }
                }
                Goal::Compact { max_tiles } => {
                    if w.industrial_footprint() > max_tiles {
                        c.checkpoint.produced = produced;
                        c.supplied = 0;
                    } else {
                        c.supplied = produced.saturating_sub(c.checkpoint.produced).min(c.amount);
                    }
                }
                Goal::Throughput { per_minute } => {
                    if w.ticks.saturating_sub(c.checkpoint.tick) >= 100 {
                        let amount = produced.saturating_sub(c.checkpoint.produced);
                        c.checkpoint.streak = if amount.saturating_mul(6) >= per_minute {
                            c.checkpoint.streak + 100
                        } else {
                            0
                        };
                        c.supplied = c.checkpoint.streak.min(c.amount);
                        c.checkpoint.tick = w.ticks;
                        c.checkpoint.produced = produced;
                    }
                }
                Goal::Reliability => {
                    if w.ticks.saturating_sub(c.checkpoint.tick) >= 100 {
                        let amount = produced.saturating_sub(c.checkpoint.produced);
                        c.checkpoint.streak = if amount > 0 && !c.checkpoint.blocked {
                            c.checkpoint.streak + 100
                        } else {
                            0
                        };
                        c.supplied = c.checkpoint.streak.min(c.amount);
                        c.checkpoint.blocked = false;
                        c.checkpoint.tick = w.ticks;
                        c.checkpoint.produced = produced;
                    }
                }
                Goal::Logistics { sources } => {
                    if w.ticks.saturating_sub(c.checkpoint.tick) >= 100 {
                        let imports = std::array::from_fn::<_, 4, _>(|i| {
                            w.stats.import_sources[i].get(c.resource)
                        });
                        let count = imports
                            .iter()
                            .zip(c.checkpoint.imports)
                            .filter(|(now, previous)| **now > *previous)
                            .count();
                        c.checkpoint.streak = if count >= sources {
                            c.checkpoint.streak + 100
                        } else {
                            0
                        };
                        c.supplied = c.checkpoint.streak.min(c.amount);
                        c.checkpoint.imports = imports;
                        c.checkpoint.tick = w.ticks;
                    }
                }
                Goal::Supply => {}
            }
            if c.complete() {
                events.push(format!(
                    "Engineering verified: {}. Survey mark recorded.",
                    c.title
                ));
            }
        }
        for event in events {
            self.event(event);
        }
    }
}
