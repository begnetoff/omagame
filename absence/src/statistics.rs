use crate::sim::{Game, Inventory, RESOURCES, World};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
pub const HISTORY_LIMIT: usize = 361;
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sample {
    pub local: u64,
    pub global: u64,
    pub produced: Inventory,
    pub consumed: Inventory,
    pub imported: Inventory,
    pub exported: Inventory,
    pub stock: Inventory,
    pub energy_used: u64,
    pub energy_generated: u64,
    pub supply: u32,
    pub demand: u32,
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Statistics {
    pub consumed: Inventory,
    #[serde(default)]
    pub production_energy: [u64; 7],
    pub imported: Inventory,
    pub exported: Inventory,
    pub energy_used: u64,
    pub energy_generated: u64,
    #[serde(default)]
    pub import_sources: [Inventory; 4],
    #[serde(default)]
    pub blocked: bool,
    pub history: VecDeque<Sample>,
}
impl World {
    pub fn stock(&self) -> Inventory {
        let mut stock = Inventory::default();
        for b in self.buildings.values() {
            for r in RESOURCES {
                stock.add(r, b.input.get(r) + b.output.get(r));
            }
        }
        stock
    }
    pub fn record_statistics(&mut self, global: u64) {
        let sample = Sample {
            local: self.ticks,
            global,
            produced: self.produced.clone(),
            consumed: self.stats.consumed.clone(),
            imported: self.stats.imported.clone(),
            exported: self.stats.exported.clone(),
            stock: self.stock(),
            energy_used: self.stats.energy_used,
            energy_generated: self.stats.energy_generated,
            supply: self.supply,
            demand: self.demand,
        };
        self.stats.history.push_back(sample);
        if self.stats.history.len() > HISTORY_LIMIT {
            self.stats.history.pop_front();
        }
    }
}
#[derive(Clone, Debug, Default)]
pub struct FlowReport {
    pub produced: Inventory,
    pub consumed: Inventory,
    pub imported: Inventory,
    pub exported: Inventory,
    pub stock: Inventory,
    pub elapsed: u64,
    pub used: u64,
    pub generated: u64,
}
impl Game {
    pub fn flow_report(&self, world: Option<usize>, horizon: u64) -> FlowReport {
        let mut report = FlowReport::default();
        for (_index, w) in self
            .worlds
            .iter()
            .enumerate()
            .filter(|(i, w)| w.unlocked && world.is_none_or(|selected| selected == *i))
        {
            let now = if world.is_some() { w.ticks } else { self.ticks };
            let start = if horizon == 0 {
                0
            } else {
                now.saturating_sub(horizon)
            };
            let baseline = if horizon == 0 {
                None
            } else {
                w.stats
                    .history
                    .iter()
                    .rev()
                    .find(|s| {
                        if world.is_some() {
                            s.local <= start
                        } else {
                            s.global <= start
                        }
                    })
                    .or_else(|| w.stats.history.front())
            };
            if horizon > 0 && baseline.is_none() {
                for r in RESOURCES {
                    report.stock.add(r, w.stock().get(r));
                }
                continue;
            }
            let elapsed = now.saturating_sub(
                baseline.map_or(0, |s| if world.is_some() { s.local } else { s.global }),
            );
            report.elapsed = report.elapsed.max(elapsed);
            let stock = w.stock();
            for r in RESOURCES {
                report.produced.add(
                    r,
                    w.produced
                        .get(r)
                        .saturating_sub(baseline.map_or(0, |s| s.produced.get(r))),
                );
                report.consumed.add(
                    r,
                    w.stats
                        .consumed
                        .get(r)
                        .saturating_sub(baseline.map_or(0, |s| s.consumed.get(r))),
                );
                report.imported.add(
                    r,
                    w.stats
                        .imported
                        .get(r)
                        .saturating_sub(baseline.map_or(0, |s| s.imported.get(r))),
                );
                report.exported.add(
                    r,
                    w.stats
                        .exported
                        .get(r)
                        .saturating_sub(baseline.map_or(0, |s| s.exported.get(r))),
                );
                report.stock.add(r, stock.get(r));
            }
            report.used += w
                .stats
                .energy_used
                .saturating_sub(baseline.map_or(0, |s| s.energy_used));
            report.generated += w
                .stats
                .energy_generated
                .saturating_sub(baseline.map_or(0, |s| s.energy_generated));
        }
        if world.is_none() {
            for r in RESOURCES {
                report.stock.add(r, self.cargo.get(r));
            }
        }
        report
    }
}
