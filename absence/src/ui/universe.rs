use super::*;
use absence::technology::Branch;
impl App {
    pub(super) fn sidebar_engineering(&mut self) {
        draw_rectangle(0., 72., 248., 804., panel());
        draw_line(247., 72., 247., 876., 1., edge());
        label(
            &self.font,
            &format!(
                "SPACES / {} OPEN",
                self.game.worlds.iter().filter(|w| w.unlocked).count()
            ),
            22.,
            101.,
        );
        label(&self.font, "Attention arrests local time.", 22., 122.);
        for index in 0..self.game.worlds.len() {
            let y = 137. + index as f32 * 116.;
            let r = Rect::new(20., y, 207., 105.);
            let world = &self.game.worlds[index];
            let observed = self.game.observed == Some(index);
            draw_rectangle(
                r.x,
                r.y,
                r.w,
                r.h,
                if observed {
                    theme::wash(accent(), 0.12)
                } else {
                    bg()
                },
            );
            box_border(r, if observed { accent() } else { edge() });
            text(
                &self.font,
                &format!("{:02} {}", index + 1, loc::tr(&world.name)),
                32.,
                y + 24.,
                15,
                if world.unlocked { ink() } else { muted() },
            );
            if world.unlocked {
                label(
                    &self.font,
                    &format!(
                        "SMELT {} / SOLAR {}",
                        if index == 2 {
                            "0.5x".to_owned()
                        } else {
                            format!("{}x", world.profile.smelting)
                        },
                        world.profile.solar
                    ),
                    32.,
                    y + 44.,
                );
                text(
                    &self.font,
                    if observed {
                        "II OBSERVATION FREEZE"
                    } else if self.game.paused {
                        "II GLOBAL PAUSE"
                    } else {
                        "UNOBSERVED"
                    },
                    32.,
                    y + 66.,
                    11,
                    if observed { accent() } else { amber() },
                );
                label(
                    &self.font,
                    &format!(
                        "T {:05}  POWER {}/{}",
                        world.ticks, world.demand, world.supply
                    ),
                    32.,
                    y + 88.,
                );
            } else {
                wrapped(
                    &self.font,
                    if index == 2 {
                        "Discover Precision Industry to resolve this signal."
                    } else {
                        "Discover Fracture Research to resolve this signal."
                    },
                    32.,
                    y + 50.,
                    183.,
                    11,
                    muted(),
                );
            }
            if r.contains(mouse())
                && !UI_BLOCKED.load(std::sync::atomic::Ordering::Relaxed)
                && !CAPTURE_MODE.load(std::sync::atomic::Ordering::Relaxed)
                && is_mouse_button_pressed(MouseButton::Left)
            {
                if world.unlocked {
                    self.observe(Some(index));
                } else {
                    self.overlay = Overlay::Research;
                }
            }
        }
        if button(
            &self.font,
            "UNIVERSE OVERVIEW [U]",
            Rect::new(20., 621., 207., 32.),
            self.game.observed.is_none(),
        ) {
            self.observe(None);
        }
        if button(
            &self.font,
            "STATISTICS [P]",
            Rect::new(20., 668., 207., 32.),
            false,
        ) {
            self.overlay = Overlay::Statistics;
        }
        if button(
            &self.font,
            "COMMISSIONS [C]",
            Rect::new(20., 715., 207., 32.),
            false,
        ) {
            self.overlay = Overlay::Contracts;
        }
        if button(
            &self.font,
            "EVENT HISTORY [F4]",
            Rect::new(20., 762., 207., 32.),
            false,
        ) {
            self.overlay = Overlay::Events;
        }
        if button(
            &self.font,
            "FIELD GUIDE [F1]",
            Rect::new(20., 831., 207., 28.),
            false,
        ) {
            self.overlay = Overlay::Guide;
        }
    }
    pub(super) fn universe_panel(&mut self) {
        label(
            &self.font,
            "UNIVERSE OVERVIEW / PASSIVE TELEMETRY",
            268.,
            98.,
        );
        text(&self.font, "NO DIRECT OBSERVATION", 970., 98., 10, amber());
        draw_rectangle(MAP.x, MAP.y, MAP.w, MAP.h, bg());
        let cards = [
            Rect::new(280., 145., 370., 242.),
            Rect::new(746., 145., 370., 242.),
            Rect::new(280., 448., 370., 242.),
            Rect::new(746., 448., 370., 242.),
        ];
        let centers = cards.map(|r| vec2(r.x + r.w / 2., r.y + r.h / 2.));
        let mut routes = std::collections::BTreeMap::<(usize, usize), (u32, u32)>::new();
        for (w, world) in self.game.worlds.iter().enumerate() {
            for b in world.buildings.values() {
                if let Some((target, _, id)) = b.destination {
                    let value = routes.entry((w, target)).or_default();
                    value.0 += 1;
                    value.1 += self
                        .game
                        .shipments
                        .iter()
                        .filter(|s| s.target == id)
                        .count() as u32;
                }
            }
        }
        for ((from, to), (links, load)) in routes {
            if from >= 4 || to >= 4 {
                continue;
            }
            let (a, b) = (centers[from], centers[to]);
            draw_line(a.x, a.y, b.x, b.y, 1.5, accent());
            let mid = (a + b) / 2.;
            let dir = (b - a).normalize();
            let side = vec2(-dir.y, dir.x);
            draw_triangle(
                mid + dir * 8.,
                mid - dir * 5. + side * 5.,
                mid - dir * 5. - side * 5.,
                accent(),
            );
            label(
                &self.font,
                &format!("{links} links / {load} queued"),
                mid.x - 60.,
                mid.y - 12.,
            );
        }
        for (index, r) in cards.into_iter().enumerate() {
            let w = &self.game.worlds[index];
            draw_rectangle(r.x, r.y, r.w, r.h, panel());
            box_border(
                r,
                if self.design.overview_world == index {
                    accent()
                } else {
                    edge()
                },
            );
            text(
                &self.font,
                &w.name.to_uppercase(),
                r.x + 18.,
                r.y + 30.,
                18,
                if w.unlocked { ink() } else { muted() },
            );
            label(&self.font, &w.profile.name, r.x + 18., r.y + 53.);
            if w.unlocked {
                let warnings = w
                    .buildings
                    .values()
                    .filter(|b| {
                        matches!(
                            b.status,
                            Status::NoPower | Status::OutputFull | Status::Waiting
                        )
                    })
                    .count();
                text(
                    &self.font,
                    &format!("UNOBSERVED  /  T {:06}", w.ticks),
                    r.x + 18.,
                    r.y + 84.,
                    12,
                    accent(),
                );
                text(
                    &self.font,
                    &format!("POWER {}/{}    WARNINGS {}", w.demand, w.supply, warnings),
                    r.x + 18.,
                    r.y + 111.,
                    12,
                    if warnings > 0 { amber() } else { ink() },
                );
                let mut produced: Vec<_> = RESOURCES
                    .into_iter()
                    .filter(|&r| w.produced.get(r) > 0)
                    .collect();
                produced.sort_by_key(|&r| std::cmp::Reverse(w.produced.get(r)));
                let line = produced
                    .into_iter()
                    .take(2)
                    .map(|r| format!("{} {}", w.produced.get(r), loc::tr(r.name())))
                    .collect::<Vec<_>>()
                    .join(" / ");
                label(
                    &self.font,
                    if line.is_empty() {
                        "No industrial output yet"
                    } else {
                        &line
                    },
                    r.x + 18.,
                    r.y + 140.,
                );
                if r.contains(mouse())
                    && !UI_BLOCKED.load(std::sync::atomic::Ordering::Relaxed)
                    && !CAPTURE_MODE.load(std::sync::atomic::Ordering::Relaxed)
                    && is_mouse_button_pressed(MouseButton::Left)
                {
                    self.design.overview_world = index;
                }
                if button(
                    &self.font,
                    "OBSERVE / FREEZE",
                    Rect::new(r.x + 18., r.y + 167., 210., 32.),
                    false,
                ) {
                    self.observe(Some(index));
                }
                if button(
                    &self.font,
                    "STATS",
                    Rect::new(r.x + 240., r.y + 167., 112., 32.),
                    false,
                ) {
                    self.design.stats_world = Some(index);
                    self.overlay = Overlay::Statistics;
                }
            } else {
                wrapped(
                    &self.font,
                    if index == 2 {
                        "Cold precision, slow smelting and abundant Crystal. Open Precision Industry."
                    } else {
                        "Spatial rifts, rare minerals and faster Portals. Open Fracture Research."
                    },
                    r.x + 18.,
                    r.y + 93.,
                    334.,
                    13,
                    muted(),
                );
                if button(
                    &self.font,
                    "RESEARCH REQUIREMENTS",
                    Rect::new(r.x + 18., r.y + 167., 334., 32.),
                    false,
                ) {
                    self.overlay = Overlay::Research;
                }
            }
        }
        label(
            &self.font,
            "Selecting a node reads telemetry. Only Observe opens and freezes its map.",
            279.,
            723.,
        );
    }
    pub(super) fn research_panel(&mut self) {
        label(
            &self.font,
            "DISCOVERY / INDEPENDENT ENGINEERING BRANCHES",
            250.,
            148.,
        );
        text(
            &self.font,
            "New tools. Different answers.",
            250.,
            200.,
            28,
            ink(),
        );
        let alloy: u32 = self
            .game
            .worlds
            .iter()
            .map(|w| w.produced.get(Resource::Alloy))
            .fold(0, u32::saturating_add);
        let circuits: u32 = self
            .game
            .worlds
            .iter()
            .map(|w| w.produced.get(Resource::Circuit))
            .fold(0, u32::saturating_add);
        let foundation = [
            (
                "Electronics",
                self.game.electronics,
                format!(
                    "Produce {alloy}/5 Alloy. Cost: 2 Alloy + 4 Conductors. Opens Solar and alternate recipes."
                ),
            ),
            (
                "Interconnection",
                self.game.portals,
                format!(
                    "Electronics + {circuits}/4 industrial Circuits. Opens powered interworld Portals."
                ),
            ),
        ];
        for (i, (name, done, requirement)) in foundation.into_iter().enumerate() {
            let x = 250. + i as f32 * 474.;
            self.research_card(name, &requirement, done, x, 241.);
            if button(
                &self.font,
                if done { "DISCOVERED" } else { "DISCOVER" },
                Rect::new(x + 16., 339., 418., 28.),
                done,
            ) {
                if (i == 0 && !self.game.electronics)
                    || (i == 1 && self.game.electronics && !self.game.portals)
                {
                    self.cmd(Command::Research);
                } else {
                    self.message("Follow the displayed foundation requirements");
                }
            }
        }
        for (i, branch) in [
            Branch::Logistics,
            Branch::Power,
            Branch::Precision,
            Branch::Exploration,
        ]
        .into_iter()
        .enumerate()
        {
            let x = 250. + (i % 2) as f32 * 474.;
            let y = 390. + (i / 2) as f32 * 149.;
            let done = self.game.research.has(branch);
            self.research_card(
                branch.name(),
                &self.game.research_requirement(branch),
                done,
                x,
                y,
            );
            if button(
                &self.font,
                if done { "DISCOVERED" } else { "DISCOVER" },
                Rect::new(x + 16., y + 98., 418., 28.),
                done,
            ) {
                self.cmd(Command::Discover(branch));
            }
        }
    }
    fn research_card(&self, name: &str, requirement: &str, done: bool, x: f32, y: f32) {
        box_border(Rect::new(x, y, 450., 136.), edge());
        text(
            &self.font,
            name,
            x + 16.,
            y + 29.,
            17,
            if done { accent() } else { ink() },
        );
        wrapped(&self.font, requirement, x + 16., y + 54., 418., 11, muted());
    }
    pub(super) fn events_panel(&mut self) {
        label(&self.font, "EVENT HISTORY / LAST 50 RECORDS", 250., 148.);
        text(
            &self.font,
            "Signals across the silence.",
            250.,
            200.,
            28,
            ink(),
        );
        for (i, event) in self.game.events.iter().rev().take(14).enumerate() {
            text(
                &self.font,
                &format!("{:02}", self.game.events.len() - i),
                250.,
                249. + i as f32 * 32.,
                11,
                accent(),
            );
            wrapped(
                &self.font,
                event,
                291.,
                249. + i as f32 * 32.,
                880.,
                12,
                muted(),
            );
        }
    }
}
