use super::*;
use absence::lab::Experiment;
impl App {
    pub(super) fn enter_lab(&mut self) {
        if self.tutorial.is_some() {
            self.message("Leave practice before entering the Engineering Lab.");
            return;
        }
        if self.game.lab {
            return;
        }
        self.design.lab_from_title = self.title;
        self.campaign = Some(self.game.clone());
        let blueprints = self.game.blueprints.clone();
        self.game = Game::laboratory(self.game.seed);
        self.game.blueprints = blueprints;
        self.title = false;
        self.overlay = Overlay::Lab;
        self.selected = None;
        self.tool = None;
        self.design.preview = None;
        self.design.selection = None;
        self.design.lab_result = None;
        self.design.lab_remaining = 0;
        self.acc = 0.;
        self.toast.clear();
    }
    pub(super) fn leave_lab(&mut self) {
        let Some(mut campaign) = self.campaign.take() else {
            return;
        };
        campaign.blueprints = self.game.blueprints.clone();
        self.game = campaign;
        self.title = self.design.lab_from_title;
        self.design.lab_remaining = 0;
        self.overlay = Overlay::None;
        self.tool = None;
        self.selected = None;
        self.design.preview = None;
        self.design.selection = None;
        self.acc = 0.;
        self.message("Returned to campaign. Only blueprint library changes were retained.");
    }
    pub(super) fn stop_lab_run(&mut self) {
        self.design.lab_remaining = 0;
        let world = self.design.lab_world;
        self.observe(Some(world));
        self.overlay = Overlay::Lab;
    }
    pub(super) fn lab_slice(&mut self) {
        if !self.game.lab {
            self.design.lab_remaining = 0;
            return;
        }
        let n = self.design.lab_remaining.min(100);
        match self.game.run_experiment_for(self.design.lab_world, n) {
            Ok(result) => {
                if let Some(ref mut total) = self.design.lab_result {
                    total.ticks += result.ticks;
                    total.energy += result.energy;
                    total.cost = result.cost;
                    total.footprint = result.footprint;
                    for r in RESOURCES {
                        total.produced.add(r, result.produced.get(r));
                        total.consumed.add(r, result.consumed.get(r));
                    }
                } else {
                    self.design.lab_result = Some(result);
                }
                self.design.lab_remaining -= n;
            }
            Err(e) => {
                self.message(e);
                self.stop_lab_run();
                return;
            }
        }
        let blocked = self.game.worlds[self.design.lab_world]
            .buildings
            .values()
            .any(|b| matches!(b.status, Status::NoPower | Status::OutputFull));
        if self.design.lab_remaining == 0 || (self.design.lab_until_block && blocked) {
            self.stop_lab_run();
        }
    }
    fn begin_lab_run(&mut self, ticks: u32, until: bool) {
        self.design.lab_world = self.game.observed.unwrap_or(self.design.overview_world);
        self.design.lab_result = None;
        self.design.lab_remaining = ticks.min(10000);
        self.design.lab_until_block = until;
        self.observe(None);
        self.overlay = Overlay::Lab;
    }
    pub(super) fn lab_panel(&mut self) {
        label(
            &self.font,
            "ENGINEERING LAB / ISOLATED FROM CAMPAIGN",
            250.,
            148.,
        );
        text(
            &self.font,
            "Ask the machinery a question.",
            250.,
            200.,
            28,
            ink(),
        );
        if !self.game.lab {
            wrapped(
                &self.font,
                "The campaign is held while you experiment. All technologies and test resources are available here. Sources and Sinks are test boundaries. Stocks, technology, energy, statistics and elapsed time cannot return to the campaign; the blueprint library can.",
                250.,
                272.,
                890.,
                16,
                muted(),
            );
            if button(
                &self.font,
                "ENTER ENGINEERING LAB",
                Rect::new(250., 455., 922., 48.),
                true,
            ) {
                self.enter_lab();
            }
            return;
        }
        if self.design.lab_remaining > 0 {
            text(
                &self.font,
                &format!("RUNNING / {} TICKS REMAIN", self.design.lab_remaining),
                250.,
                252.,
                20,
                accent(),
            );
            wrapped(
                &self.font,
                "Observation is released during the experiment. The map behind this panel is passive telemetry. The run is bounded and can be interrupted.",
                250.,
                298.,
                900.,
                14,
                muted(),
            );
            if button(
                &self.font,
                "STOP / OBSERVE SNAPSHOT",
                Rect::new(250., 400., 922., 45.),
                false,
            ) {
                self.stop_lab_run();
            }
            return;
        }
        let world = self.game.observed.unwrap_or(self.design.overview_world);
        let profile = self.game.worlds[world].profile.clone();
        label(
            &self.font,
            &format!("TEST WORLD: {}", self.game.worlds[world].name),
            250.,
            247.,
        );
        if button(
            &self.font,
            &format!("STARLIGHT: {} POWER / ARRAY", profile.solar),
            Rect::new(250., 272., 430., 35.),
            false,
        ) {
            self.cmd(Command::LabConditions {
                world,
                solar: if profile.solar == 6 {
                    2
                } else {
                    profile.solar + 1
                },
                smelting: profile.smelting,
            });
        }
        if button(
            &self.font,
            &format!("SMELTING PROGRESS: {}x", profile.smelting),
            Rect::new(250., 319., 430., 35.),
            false,
        ) {
            self.cmd(Command::LabConditions {
                world,
                solar: profile.solar,
                smelting: profile.smelting % 3 + 1,
            });
        }
        for (i, ticks) in [10, 100, 1000].into_iter().enumerate() {
            if button(
                &self.font,
                &format!("{ticks} ticks"),
                Rect::new(250. + i as f32 * 148., 380., 134., 36.),
                false,
            ) {
                self.begin_lab_run(ticks, false);
            }
        }
        if button(
            &self.font,
            "RUN UNTIL BLOCKED / MAX 10,000 TICKS",
            Rect::new(250., 433., 430., 38.),
            false,
        ) {
            self.begin_lab_run(10000, true);
        }
        if button(
            &self.font,
            "KEEP RESULT A",
            Rect::new(250., 491., 207., 33.),
            false,
        ) {
            self.design.lab_a = self.design.lab_result.clone();
        }
        if button(
            &self.font,
            "KEEP RESULT B",
            Rect::new(473., 491., 207., 33.),
            false,
        ) {
            self.design.lab_b = self.design.lab_result.clone();
        }
        if let Some(result) = &self.design.lab_result {
            self.experiment_summary("LATEST EXPERIMENT", result, 730., 248.);
        } else {
            wrapped(
                &self.font,
                "Place test Sources, real production structures and a Sink from F2. Choose source materials in Configure. Then run a bounded experiment and compare the measured results.",
                730.,
                258.,
                430.,
                14,
                muted(),
            );
        }
        for (i, (name, result)) in [
            ("A", self.design.lab_a.as_ref()),
            ("B", self.design.lab_b.as_ref()),
        ]
        .into_iter()
        .enumerate()
        {
            if let Some(result) = result {
                let y = 563. + i as f32 * 40.;
                let products = result.produced.get(Resource::Alloy)
                    + result.produced.get(Resource::Conductor)
                    + result.produced.get(Resource::Circuit);
                text(
                    &self.font,
                    &format!(
                        "{}: {} ticks | {} products | {} energy | {} tiles",
                        name, result.ticks, products, result.energy, result.footprint
                    ),
                    250.,
                    y,
                    13,
                    accent(),
                );
            }
        }
        if button(
            &self.font,
            "RETURN TO CAMPAIGN / KEEP BLUEPRINTS",
            Rect::new(250., 672., 922., 42.),
            false,
        ) {
            self.leave_lab();
        }
    }
    fn experiment_summary(&self, title: &str, result: &Experiment, x: f32, y: f32) {
        label(&self.font, title, x, y);
        text(
            &self.font,
            &format!("{} ACTIVE TICKS / {} ENERGY", result.ticks, result.energy),
            x,
            y + 31.,
            16,
            accent(),
        );
        for (i, r) in RESOURCES.into_iter().enumerate() {
            text(
                &self.font,
                &format!(
                    "{}: {} produced / {} consumed",
                    r.name(),
                    result.produced.get(r),
                    result.consumed.get(r)
                ),
                x,
                y + 65. + i as f32 * 26.,
                13,
                ink(),
            );
        }
        wrapped(
            &self.font,
            &format!(
                "Cost: {} Alloy, {} Conductors, {} Circuits. Footprint: {} tiles. Test Sources and Sinks are excluded from construction cost and footprint.",
                result.cost.get(Resource::Alloy),
                result.cost.get(Resource::Conductor),
                result.cost.get(Resource::Circuit),
                result.footprint
            ),
            x,
            y + 265.,
            430.,
            12,
            muted(),
        );
    }
}
