use super::*;
use absence::tutorial::{GENERATOR, START, STEPS, STORAGE, Tutorial};
pub(super) struct PracticeView {
    design: DesignUi,
    camera: Vec2,
    zoom: f32,
    speed: u32,
    selected: Option<usize>,
    tool: Option<Kind>,
    dir: u8,
    demolish: bool,
    grid: bool,
}
impl App {
    pub(super) fn enter_tutorial(&mut self) {
        if self.tutorial.is_some() {
            self.overlay = Overlay::None;
            return;
        }
        if self.game.lab {
            self.leave_lab();
        }
        self.practice_view = Some(PracticeView {
            design: std::mem::take(&mut self.design),
            camera: self.camera,
            zoom: self.zoom,
            speed: self.speed,
            selected: self.selected,
            tool: self.tool,
            dir: self.dir,
            demolish: self.demolish,
            grid: self.grid,
        });
        self.tutorial = Some(Tutorial::begin(&mut self.game, self.title, self.ephemeral));
        self.ephemeral = true;
        self.title = false;
        self.overlay = Overlay::None;
        self.reset_practice_view();
        self.last_event.clear();
        self.toast.clear();
    }
    fn reset_practice_view(&mut self) {
        let file = absence::save::data_dir()
            .parent()
            .unwrap()
            .join("blueprints/module.json")
            .display()
            .to_string();
        self.design = DesignUi {
            file,
            favorites: self.preferences.favorites.clone(),
            ..Default::default()
        };
        self.selected = None;
        self.tool = None;
        self.dir = 0;
        self.demolish = false;
        self.camera = vec2(28., 31.);
        self.zoom = 36.;
        self.speed = 1;
        self.acc = 0.;
    }
    pub(super) fn leave_tutorial(&mut self) {
        if let Some(t) = self.tutorial.take() {
            self.game = t.held;
            self.title = t.from_title;
            self.ephemeral = t.was_ephemeral;
            self.overlay = Overlay::None;
            self.reset_practice_view();
            if let Some(v) = self.practice_view.take() {
                self.design = v.design;
                self.design.favorites = self.preferences.favorites.clone();
                self.camera = v.camera;
                self.zoom = v.zoom;
                self.speed = v.speed;
                self.selected = v.selected;
                self.tool = v.tool;
                self.dir = v.dir;
                self.demolish = v.demolish;
                self.grid = v.grid;
            }
            self.autosave = get_time();
            self.last_event = self.game.events.last().cloned().unwrap_or_default();
            self.message("Practice finished. Your campaign is unchanged.");
        }
    }
    pub(super) fn capture_practice_step(&mut self, step: usize) {
        self.game = Game::new(7421);
        let mut t = self.tutorial.take().expect("Practice capture session");
        t.step = step;
        let mut build = |pos, kind| {
            self.game
                .command(Command::Build {
                    world: 0,
                    pos,
                    kind,
                    dir: 0,
                })
                .expect("Practice structure")
        };
        if step >= 2 {
            build(START, Kind::Extractor);
        }
        if step >= 3 {
            for (p, k) in [
                (START + 1, Kind::Conveyor),
                (START + 2, Kind::Furnace),
                (STORAGE, Kind::Storage),
            ] {
                build(p, k);
            }
        }
        if step >= 4 {
            build(GENERATOR, Kind::Generator);
            self.game
                .command(Command::Load {
                    world: 0,
                    pos: GENERATOR,
                    resource: Resource::Carbon,
                })
                .unwrap();
        }
        if step >= 5 {
            self.game.command(Command::Observe(Some(1))).unwrap();
            self.game.advance(130);
            self.game.command(Command::Observe(Some(0))).unwrap();
            self.selected = Some(STORAGE);
        }
        if step >= 6 {
            self.game
                .command(Command::Collect {
                    world: 0,
                    pos: STORAGE,
                })
                .unwrap();
        }
        if step >= 7 {
            self.game.command(Command::Research).unwrap();
        }
        self.game.step_mode = true;
        self.tutorial = Some(t);
    }
    pub(super) fn practice_inspector(&self) {
        text(&self.font, "PRACTICE CONTROLS", 1170., 146., 16, ink());
        for (title, body, y) in [
            (
                "BUILD AND INSPECT",
                "1-5: choose a building. R: turn its output. Click a marked tile to build. Escape: put the tool away. Click a machine to inspect its buffers and load fuel.",
                200.,
            ),
            (
                "TIME IS A TOOL",
                "The selected world is frozen. Tab switches worlds; Ctrl+1 returns to Origin. Machines in Origin work only while you look elsewhere. Menus pause every world.",
                405.,
            ),
            (
                "SAFE TO EXPERIMENT",
                "Restart resets practice. Leave Tutorial returns to your previous screen and campaign. Practice never overwrites a save slot. F1 opens the reference guide.",
                610.,
            ),
        ] {
            label(&self.font, title, 1170., y);
            wrapped(&self.font, body, 1170., y + 31., 245., 12, muted());
        }
    }
    pub(super) fn tutorial_panel(&mut self) {
        let Some(t) = &self.tutorial else {
            return;
        };
        let step = t.step;
        let ready = t.ready(&self.game);
        if let Some(target) = t.target()
            && self.game.observed == Some(0)
        {
            let origin = vec2(MAP.x + MAP.w / 2., MAP.y + MAP.h / 2.) - self.camera * self.zoom;
            let targets: Vec<usize> = if step == 2 {
                vec![START + 1, START + 2, STORAGE]
            } else {
                vec![target]
            };
            for p in targets {
                let v = origin + vec2((p % SIZE) as f32, (p / SIZE) as f32) * self.zoom;
                if v.x >= MAP.x
                    && v.x + self.zoom <= MAP.right()
                    && v.y >= MAP.y
                    && v.y + self.zoom < 560.
                {
                    draw_rectangle_lines(
                        v.x - 2.,
                        v.y - 2.,
                        self.zoom + 4.,
                        self.zoom + 4.,
                        2.,
                        amber(),
                    );
                }
            }
        }
        draw_rectangle(260., 562., 876., 168., panel());
        box_border(Rect::new(260., 562., 876., 168.), accent());
        label(
            &self.font,
            &format!("PRACTICE / {} OF {}", step + 1, STEPS),
            278.,
            583.,
        );
        text(&self.font, t.title(), 278., 611., 18, ink());
        wrapped(&self.font, t.instruction(), 278., 636., 820., 12, ink());
        if step == 4 {
            text(
                &self.font,
                &format!(
                    "ALLOY PRODUCED: {} / 5",
                    self.game.worlds[0].produced.get(Resource::Alloy)
                ),
                278.,
                714.,
                12,
                amber(),
            );
        } else if step == 3 {
            let fueled = self.game.worlds[0]
                .buildings
                .get(&GENERATOR)
                .is_some_and(|b| b.input.get(Resource::Carbon) > 0);
            label(
                &self.font,
                if fueled {
                    "FUEL LOADED"
                } else {
                    "SELECT GENERATOR, THEN LOAD CARBON"
                },
                278.,
                714.,
            );
        } else if step == 2 {
            label(
                &self.font,
                "[2] CONVEYOR  >  [3] FURNACE  >  [5] STORAGE",
                278.,
                714.,
            );
        }
        if button(
            &self.font,
            "LEAVE TUTORIAL",
            Rect::new(1004., 572., 120., 28.),
            false,
        ) {
            self.leave_tutorial();
            return;
        }
        if step == STEPS - 1 {
            if button(&self.font, "RETURN", Rect::new(970., 688., 154., 31.), true) {
                self.leave_tutorial();
            }
        } else if button(
            &self.font,
            if ready { "NEXT >" } else { "TASK IN PROGRESS" },
            Rect::new(970., 688., 154., 31.),
            ready,
        ) && ready
        {
            if let Some(t) = &mut self.tutorial {
                t.advance(&self.game);
            }
            self.tool = None;
        }
        if button(
            &self.font,
            "RESTART",
            Rect::new(860., 572., 130., 28.),
            false,
        ) {
            if let Some(t) = &mut self.tutorial {
                t.restart(&mut self.game);
            }
            self.reset_practice_view();
        }
    }
}
