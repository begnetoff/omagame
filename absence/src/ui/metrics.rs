use super::*;
impl App {
    pub(super) fn statistics_panel(&mut self) {
        label(
            &self.font,
            "PRODUCTION STATISTICS / MEASURED SIMULATION FLOWS",
            250.,
            148.,
        );
        text(&self.font, "Find the constraint.", 250., 196., 28, ink());
        for i in 0..=4 {
            let world = if i == 0 { None } else { Some(i - 1) };
            let name = world.map_or("Universe", |w| self.game.worlds[w].name.as_str());
            if button(
                &self.font,
                name,
                Rect::new(250. + i as f32 * 186., 219., 172., 30.),
                self.design.stats_world == world,
            ) {
                self.design.stats_world = world;
            }
        }
        for (i, (name, ticks)) in [
            ("Last minute", 600),
            ("10 minutes", 6000),
            ("Last hour", 36000),
            ("Session", 0),
        ]
        .into_iter()
        .enumerate()
        {
            if button(
                &self.font,
                name,
                Rect::new(250. + i as f32 * 237., 264., 220., 29.),
                self.design.stats_horizon == ticks,
            ) {
                self.design.stats_horizon = ticks;
            }
        }
        let report = self
            .game
            .flow_report(self.design.stats_world, self.design.stats_horizon);
        let columns = [250., 390., 477., 562., 647., 732., 825., 943., 1051.];
        for (x, name) in columns.into_iter().zip([
            "Resource", "Produced", "Consumed", "Imported", "Exported", "Stock", "Net", "P/min",
            "C/min",
        ]) {
            label(&self.font, name, x, 324.);
        }
        for (i, r) in RESOURCES.into_iter().enumerate() {
            let y = 355. + i as f32 * 27.;
            let produced = report.produced.get(r);
            let consumed = report.consumed.get(r);
            let elapsed = report.elapsed.max(1) as f64;
            let values = [
                r.name().to_string(),
                produced.to_string(),
                consumed.to_string(),
                report.imported.get(r).to_string(),
                report.exported.get(r).to_string(),
                report.stock.get(r).to_string(),
                format!("{:+}", produced as i64 - consumed as i64),
                format!("{:.1}", produced as f64 * 600. / elapsed),
                format!("{:.1}", consumed as f64 * 600. / elapsed),
            ];
            for (x, value) in columns.into_iter().zip(values) {
                text(
                    &self.font,
                    &value,
                    x,
                    y,
                    12,
                    if x == 250. { resource_color(r) } else { ink() },
                );
            }
        }
        label(
            &self.font,
            &format!(
                "ENERGY: {} USED / {} GENERATED | INDUSTRIAL FLOWS; HANDCRAFT AND CONSTRUCTION EXCLUDED",
                report.used, report.generated
            ),
            250.,
            538.,
        );
        label(
            &self.font,
            if self.design.stats_world.is_some() {
                "Rates use active LOCAL ticks; observation contributes no idle time."
            } else {
                "Universe rates use GLOBAL ticks; stock includes observer cargo. Transit is separate."
            },
            250.,
            560.,
        );
        let selected = self
            .design
            .stats_world
            .unwrap_or(self.design.overview_world);
        let w = &self.game.worlds[selected];
        let history: Vec<_> = w.stats.history.iter().collect();
        let mut production = vec![];
        let mut consumption = vec![];
        let mut power = vec![];
        let mut portal = vec![];
        let mut storage = vec![];
        for pair in history.windows(2) {
            production.push(
                pair[1]
                    .produced
                    .total()
                    .saturating_sub(pair[0].produced.total()) as f32,
            );
            consumption.push(
                pair[1]
                    .consumed
                    .total()
                    .saturating_sub(pair[0].consumed.total()) as f32,
            );
            power.push(pair[1].demand as f32);
            portal.push(
                pair[1]
                    .exported
                    .total()
                    .saturating_sub(pair[0].exported.total()) as f32,
            );
            storage.push(pair[1].stock.total() as f32);
        }
        for (i, (title, values)) in [
            ("Produced", production),
            ("Consumed", consumption),
            ("Power demand", power),
            ("Portal sent", portal),
            ("Factory stock", storage),
        ]
        .into_iter()
        .enumerate()
        {
            let x = 250. + i as f32 * 186.;
            label(&self.font, title, x, 589.);
            self.sparkline(Rect::new(x, 602., 172., 78.), &values);
        }
        label(
            &self.font,
            &format!(
                "Charts: {} / 10 active-second samples / up to one hour",
                w.name
            ),
            250.,
            706.,
        );
        if button(
            &self.font,
            "JUMP TO BOTTLENECK",
            Rect::new(860., 697., 312., 32.),
            false,
        ) {
            self.jump_to_problem(selected);
        }
    }
    fn sparkline(&self, r: Rect, values: &[f32]) {
        draw_rectangle(r.x, r.y, r.w, r.h, bg());
        box_border(r, edge());
        if values.len() < 2 {
            label(&self.font, "Collecting data", r.x + 8., r.y + 40.);
            return;
        }
        let maximum = values.iter().copied().fold(1f32, f32::max);
        for (i, pair) in values.windows(2).enumerate() {
            let x0 = r.x + i as f32 / (values.len() - 1) as f32 * r.w;
            let x1 = r.x + (i + 1) as f32 / (values.len() - 1) as f32 * r.w;
            draw_line(
                x0,
                r.bottom() - 4. - pair[0] / maximum * (r.h - 8.),
                x1,
                r.bottom() - 4. - pair[1] / maximum * (r.h - 8.),
                1.5,
                accent(),
            );
        }
    }
    pub(super) fn jump_to_problem(&mut self, w: usize) {
        if !self.game.worlds[w].unlocked {
            self.message("Discover this world first");
            return;
        }
        let problem = self.game.worlds[w]
            .buildings
            .iter()
            .find(|(_, b)| {
                matches!(
                    b.status,
                    Status::NoPower | Status::OutputFull | Status::MissingInput | Status::Waiting
                )
            })
            .map(|(&p, b)| (p, b.status.name().to_string()));
        if let Some((p, status)) = problem {
            self.observe(Some(w));
            self.selected = Some(p);
            self.camera = vec2((p % SIZE) as f32 + 0.5, (p / SIZE) as f32 + 0.5);
            self.overlay = Overlay::None;
            self.message(format!("Last active tick: {status}"));
        } else {
            self.message("No recorded machine bottleneck in this world");
        }
    }
}
impl App {
    pub(super) fn power_panel(&mut self) {
        label(&self.font, "POWER NETWORKS / LAST ACTIVE TICK", 250., 148.);
        text(
            &self.font,
            "Separate risk. Preserve energy.",
            250.,
            196.,
            28,
            ink(),
        );
        for i in 0..4 {
            if button(
                &self.font,
                &self.game.worlds[i].name,
                Rect::new(250. + i as f32 * 237., 219., 220., 30.),
                self.design.overview_world == i,
            ) {
                self.design.overview_world = i;
                self.design.power_page = 0;
            }
        }
        let selected = self.design.overview_world;
        let world = &self.game.worlds[selected];
        let legacy = world.legacy_power;
        let pending = world.power.dirty;
        if button(
            &self.font,
            if legacy {
                "STARTER BUS / CONVERT TO LOCAL"
            } else {
                "LOCAL GRIDS / RESTORE STARTER BUS"
            },
            Rect::new(250., 269., 450., 36.),
            legacy,
        ) {
            self.cmd(Command::GridMode {
                world: selected,
                local: legacy,
            });
        }
        if button(
            &self.font,
            "SHOW WIRING [K]",
            Rect::new(728., 269., 444., 36.),
            self.design.layer == 2,
        ) {
            self.design.layer = 2;
            self.overlay = Overlay::None;
        }
        label(
            &self.font,
            if pending {
                "Topology changes are pending the next active tick. Coverage diamonds show current pole reach."
            } else {
                "Pole link: 6 Manhattan tiles. Coverage: 3 tiles. Priorities allocate High before Normal before Low."
            },
            250.,
            333.,
        );
        for (x, name) in [
            (250., "Grid"),
            (350., "Supply"),
            (470., "Demand"),
            (600., "Used"),
            (720., "Stored"),
            (935., "Members"),
            (1050., "Reserve ticks"),
        ] {
            label(&self.font, name, x, 369.);
        }
        let world = &self.game.worlds[selected];
        let start = self.design.power_page * 6;
        for (i, network) in world.power.networks.iter().skip(start).take(6).enumerate() {
            let y = 408. + i as f32 * 43.;
            let deficit = network.demand.saturating_sub(network.source_capacity);
            let reserve = network
                .stored
                .checked_div(deficit)
                .map_or_else(|| "stable".into(), |ticks| ticks.to_string());
            let values = [
                (250., format!("{:02}", start + i + 1)),
                (350., network.supply.to_string()),
                (470., network.demand.to_string()),
                (600., network.used.to_string()),
                (720., format!("{} / {}", network.stored, network.capacity)),
                (935., network.members.len().to_string()),
                (1050., reserve),
            ];
            for (x, value) in values {
                text(
                    &self.font,
                    &value,
                    x,
                    y,
                    13,
                    if network.demand > network.supply {
                        amber()
                    } else {
                        ink()
                    },
                );
            }
        }
        if button(
            &self.font,
            "PREVIOUS",
            Rect::new(250., 682., 180., 30.),
            false,
        ) {
            self.design.power_page = self.design.power_page.saturating_sub(1);
        }
        if button(&self.font, "NEXT", Rect::new(450., 682., 180., 30.), false)
            && self.game.worlds[selected].power.networks.len() > (self.design.power_page + 1) * 6
        {
            self.design.power_page += 1;
        }
        label(
            &self.font,
            "Reserve estimate assumes the displayed source capacity and demand remain constant.",
            250.,
            654.,
        );
    }
}
