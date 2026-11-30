use crate::{sim::*, technology::Research};
#[derive(Clone, Debug, Default)]
pub struct Experiment {
    pub ticks: u32,
    pub produced: Inventory,
    pub consumed: Inventory,
    pub energy: u64,
    pub cost: Inventory,
    pub footprint: usize,
}
impl Game {
    pub fn laboratory(seed: u64) -> Self {
        let mut game = Self::new(seed);
        game.lab = true;
        game.step_mode = true;
        game.electronics = true;
        game.portals = true;
        game.research = Research {
            logistics: true,
            power: true,
            precision: true,
            exploration: true,
        };
        game.cargo = Inventory([20; 7]);
        for w in &mut game.worlds {
            w.unlocked = true;
        }
        game.events =
            vec!["Engineering Lab: fixtures are temporary. Only blueprints can leave.".into()];
        game
    }
    pub fn run_experiment(&mut self, ticks: u32) -> Result<Experiment, String> {
        self.run_experiment_for(self.observed.unwrap_or(0), ticks)
    }
    pub fn run_experiment_for(&mut self, world: usize, ticks: u32) -> Result<Experiment, String> {
        if !self.lab {
            return Err("Experiments are restricted to Engineering Lab".into());
        }
        if ticks == 0 || ticks > 1000 {
            return Err("Choose 1 to 1,000 ticks per bounded experiment".into());
        }
        if self.paused {
            return Err("Resume the laboratory before stepping".into());
        }
        if world >= self.worlds.len() || !self.worlds[world].unlocked {
            return Err("Unknown laboratory world".into());
        }
        let before = self.worlds[world].stats.clone();
        let produced = self.worlds[world].produced.clone();
        let observed = self.observed;
        self.observed = None;
        self.advance(ticks);
        self.observed = observed;
        let mut result = Experiment {
            ticks,
            ..Default::default()
        };
        for r in RESOURCES {
            result.produced.add(
                r,
                self.worlds[world]
                    .produced
                    .get(r)
                    .saturating_sub(produced.get(r)),
            );
            result.consumed.add(
                r,
                self.worlds[world]
                    .stats
                    .consumed
                    .get(r)
                    .saturating_sub(before.consumed.get(r)),
            );
        }
        result.energy = self.worlds[world].stats.energy_used - before.energy_used;
        let positions: Vec<_> = self.worlds[world]
            .buildings
            .iter()
            .filter(|(_, b)| !matches!(b.kind, Kind::LabSource | Kind::LabSink))
            .map(|(&p, b)| {
                for (r, n) in b.kind.cost() {
                    result.cost.add(r, n);
                }
                p
            })
            .collect();
        if let (Some(min_x), Some(max_x), Some(min_y), Some(max_y)) = (
            positions.iter().map(|p| p % SIZE).min(),
            positions.iter().map(|p| p % SIZE).max(),
            positions.iter().map(|p| p / SIZE).min(),
            positions.iter().map(|p| p / SIZE).max(),
        ) {
            result.footprint = (max_x - min_x + 1) * (max_y - min_y + 1);
        }
        Ok(result)
    }
    pub fn lab_conditions(
        &mut self,
        w: usize,
        solar: u32,
        smelting: u32,
    ) -> Result<String, String> {
        if !self.lab {
            return Err("World-condition editing is restricted to Engineering Lab".into());
        }
        self.editable(w, 0)?;
        if !(2..=6).contains(&solar) || !(1..=3).contains(&smelting) {
            return Err("Solar must be 2–6 and smelting 1–3".into());
        }
        self.worlds[w].profile.solar = solar;
        self.worlds[w].profile.smelting = smelting;
        Ok("Laboratory conditions updated".into())
    }
}
