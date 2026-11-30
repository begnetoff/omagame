use super::*;
use absence::campaign::Goal;
impl App {
    pub(super) fn commission_board_v3(&mut self) {
        label(
            &self.font,
            &format!("COMMISSION BOARD / SURVEY {:02}", self.game.survey + 1),
            250.,
            148.,
        );
        text(
            &self.font,
            "Engineering is more than volume.",
            250.,
            197.,
            27,
            ink(),
        );
        if button(
            &self.font,
            "SURVEY REQUESTS",
            Rect::new(250., 216., 450., 28.),
            self.design.commission_tab == 0,
        ) {
            self.design.commission_tab = 0;
            self.design.commission_page = 0;
        }
        if button(
            &self.font,
            "ENGINEERING TRIALS",
            Rect::new(724., 216., 450., 28.),
            self.design.commission_tab == 1,
        ) {
            self.design.commission_tab = 1;
            self.design.commission_page = 0;
        }
        let contracts = if self.design.commission_tab == 0 {
            self.game.contracts.clone()
        } else {
            self.game.engineering_tasks.clone()
        };
        let start = self.design.commission_page * 3;
        for (row, c) in contracts.iter().skip(start).take(3).enumerate() {
            let index = start + row;
            let x = 250. + row as f32 * 314.;
            box_border(Rect::new(x, 277., 294., 355.), edge());
            label(
                &self.font,
                &format!(
                    "{} / {}",
                    loc::tr(&self.game.worlds[c.world].name),
                    loc::tr(if c.goal == Goal::Supply {
                        "SUPPLY"
                    } else {
                        "MEASURED"
                    })
                ),
                x + 18.,
                307.,
            );
            text(
                &self.font,
                &c.title,
                x + 18.,
                339.,
                16,
                if c.complete() { accent() } else { ink() },
            );
            wrapped(
                &self.font,
                &c.requirement(),
                x + 18.,
                379.,
                258.,
                12,
                muted(),
            );
            text(&self.font, &c.progress_text(), x + 18., 535., 12, ink());
            draw_rectangle(x + 18., 550., 258., 4., edge());
            draw_rectangle(
                x + 18.,
                550.,
                258. * c.supplied as f32 / c.amount as f32,
                4.,
                accent(),
            );
            if c.complete() {
                text(
                    &self.font,
                    "VERIFIED / SURVEY MARK",
                    x + 18.,
                    596.,
                    12,
                    accent(),
                );
            } else if c.goal == Goal::Supply {
                if button(
                    &self.font,
                    "CONSIGN SELECTED STOCK",
                    Rect::new(x + 18., 579., 258., 31.),
                    false,
                ) {
                    if let (Some(world), Some(pos)) = (self.game.observed, self.selected) {
                        self.cmd(Command::Consign {
                            world,
                            pos,
                            contract: index,
                        });
                    } else {
                        self.message("Select a Storage or Portal in the requested world first");
                    }
                }
            } else {
                label(&self.font, "AUTOMATIC / NO MATERIAL REWARD", x + 18., 596.);
            }
        }
        if self.design.commission_tab == 0 {
            if button(
                &self.font,
                "BEGIN NEXT SURVEY",
                Rect::new(250., 669., 294., 38.),
                false,
            ) {
                self.cmd(Command::NextSurvey);
            }
        } else {
            if button(
                &self.font,
                "PREVIOUS",
                Rect::new(250., 669., 140., 34.),
                false,
            ) {
                self.design.commission_page = self.design.commission_page.saturating_sub(1);
            }
            if button(&self.font, "NEXT", Rect::new(410., 669., 140., 34.), false)
                && contracts.len() > (self.design.commission_page + 1) * 3
            {
                self.design.commission_page += 1;
            }
        }
        wrapped(
            &self.font,
            if self.game.objective_complete() {
                "No real-time deadlines. Automatic trials count only active local ticks and real production. Completing a trial records one survey mark; it grants no stock."
            } else {
                "Establish the First Signal to start verification. You may plan these optional trials now. World requirements are shown on the Research screen."
            },
            580.,
            667.,
            594.,
            12,
            muted(),
        );
    }
}
