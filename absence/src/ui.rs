mod engineering;
use absence::{save, sim::*};
use engineering::DesignUi;
use macroquad::prelude::*;
const W: f32 = 1440.;
const H: f32 = 900.;
const BG: Color = Color::new(0.025, 0.045, 0.060, 1.);
const PANEL: Color = Color::new(0.043, 0.071, 0.086, 1.);
const EDGE: Color = Color::new(0.12, 0.19, 0.22, 1.);
const INK: Color = Color::new(0.83, 0.89, 0.88, 1.);
const MUTED: Color = Color::new(0.39, 0.51, 0.54, 1.);
const TEAL: Color = Color::new(0.38, 0.91, 0.74, 1.);
const AMBER: Color = Color::new(0.96, 0.70, 0.35, 1.);
const MAP: Rect = Rect::new(248., 114., 900., 628.);
#[derive(Clone, Copy, PartialEq)]
enum Overlay {
    None,
    Menu,
    Guide,
    Research,
    Cargo,
    New,
    Contracts,
    Blueprints,
    Catalog,
}
struct App {
    design: DesignUi,
    game: Game,
    font: Font,
    tool: Option<Kind>,
    dir: u8,
    selected: Option<usize>,
    camera: Vec2,
    zoom: f32,
    overlay: Overlay,
    title: bool,
    seed: String,
    slot: u8,
    speed: u32,
    acc: f64,
    last: f64,
    toast: String,
    toast_until: f64,
    demolish: bool,
    grid: bool,
    last_drag: Option<usize>,
    autosave: f64,
    confirm_new: bool,
    fullscreen: bool,
}
fn mouse() -> Vec2 {
    let (x, y) = mouse_position();
    vec2(x * W / screen_width(), y * H / screen_height())
}
fn text(font: &Font, s: &str, x: f32, y: f32, size: u16, color: Color) {
    draw_text_ex(
        s,
        x,
        y,
        TextParams {
            font: Some(font),
            font_size: size,
            color,
            ..Default::default()
        },
    );
}
fn line(x: f32, y: f32, w: f32) {
    draw_line(x, y, x + w, y, 1., EDGE);
}
fn box_border(r: Rect, color: Color) {
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 1., color);
}
fn label(font: &Font, s: &str, x: f32, y: f32) {
    text(font, s, x, y, 11, MUTED);
}
fn wrapped(font: &Font, s: &str, x: f32, mut y: f32, width: f32, size: u16, color: Color) -> f32 {
    let mut row = String::new();
    for word in s.split_whitespace() {
        let candidate = if row.is_empty() {
            word.into()
        } else {
            format!("{row} {word}")
        };
        if measure_text(&candidate, Some(font), size, 1.).width > width && !row.is_empty() {
            text(font, &row, x, y, size, color);
            y += size as f32 + 7.;
            row = word.into();
        } else {
            row = candidate;
        }
    }
    if !row.is_empty() {
        text(font, &row, x, y, size, color);
        y += size as f32 + 7.;
    }
    y
}
fn button(font: &Font, s: &str, r: Rect, active: bool) -> bool {
    let hover = r.contains(mouse());
    draw_rectangle(
        r.x,
        r.y,
        r.w,
        r.h,
        if active {
            Color::new(0.09, 0.21, 0.19, 1.)
        } else if hover {
            Color::new(0.10, 0.16, 0.18, 1.)
        } else {
            PANEL
        },
    );
    box_border(
        r,
        if active {
            TEAL
        } else if hover {
            MUTED
        } else {
            EDGE
        },
    );
    let size = 12;
    text(
        font,
        s,
        r.x + (r.w - measure_text(s, Some(font), size, 1.).width) / 2.,
        r.y + r.h / 2. + 4.,
        size,
        if active { TEAL } else { INK },
    );
    hover
        && !CAPTURE_MODE.load(std::sync::atomic::Ordering::Relaxed)
        && !UI_BLOCKED.load(std::sync::atomic::Ordering::Relaxed)
        && is_mouse_button_pressed(MouseButton::Left)
}
fn resource_color(r: Resource) -> Color {
    match r {
        Resource::Ferrite => Color::new(0.79, 0.48, 0.32, 1.),
        Resource::Silicate => Color::new(0.47, 0.73, 0.78, 1.),
        Resource::Carbon => Color::new(0.58, 0.59, 0.64, 1.),
        Resource::Alloy => AMBER,
        Resource::Conductor => TEAL,
        Resource::Circuit => Color::new(0.72, 0.62, 0.97, 1.),
        Resource::Crystal => Color::new(0.72, 0.49, 0.76, 1.),
    }
}
fn icon(k: Kind, c: Vec2, s: f32, color: Color, dir: u8) {
    let q = s * 0.36;
    match k {
        Kind::Solar => {
            draw_rectangle_lines(c.x - q, c.y - q * 0.55, q * 2., q * 1.3, 1.5, color);
            draw_line(c.x, c.y - q * 0.55, c.x, c.y + q * 0.75, 1., color);
            draw_line(c.x - q, c.y + q * 0.1, c.x + q, c.y + q * 0.1, 1., color);
            draw_circle(c.x + q * 0.65, c.y - q * 0.9, q * 0.22, color);
        }
        Kind::Splitter => {
            let rotate = |p: Vec2| match dir % 4 {
                0 => p,
                1 => vec2(-p.y, p.x),
                2 => -p,
                _ => vec2(p.y, -p.x),
            };
            for (a, b) in [
                (vec2(-q, 0.), vec2(q, 0.)),
                (vec2(0., 0.), vec2(0., q)),
                (vec2(q * 0.5, -q * 0.4), vec2(q, 0.)),
                (vec2(q * 0.5, q * 0.4), vec2(q, 0.)),
                (vec2(-q * 0.4, q * 0.5), vec2(0., q)),
                (vec2(q * 0.4, q * 0.5), vec2(0., q)),
            ] {
                let a = c + rotate(a);
                let b = c + rotate(b);
                draw_line(a.x, a.y, b.x, b.y, 1.5, color);
            }
        }
        Kind::Extractor => {
            draw_triangle_lines(
                c + vec2(0., -q),
                c + vec2(q, q),
                c + vec2(-q, q),
                1.6,
                color,
            );
            draw_line(c.x, c.y - q * 0.35, c.x, c.y + q * 0.7, 1.5, color);
        }
        Kind::Conveyor => {
            for i in -1..=1 {
                let v = vec2(i as f32 * q * 0.65, 0.);
                let rotate = |p: Vec2| match dir % 4 {
                    0 => p,
                    1 => vec2(-p.y, p.x),
                    2 => -p,
                    _ => vec2(p.y, -p.x),
                };
                let p = c + rotate(v);
                let a = rotate(vec2(-q * 0.3, -q * 0.5));
                let b = rotate(vec2(q * 0.2, 0.));
                let d = rotate(vec2(-q * 0.3, q * 0.5));
                draw_line(p.x + a.x, p.y + a.y, p.x + b.x, p.y + b.y, 1.5, color);
                draw_line(p.x + b.x, p.y + b.y, p.x + d.x, p.y + d.y, 1.5, color);
            }
        }
        Kind::Furnace => {
            draw_rectangle_lines(c.x - q, c.y - q, q * 2., q * 2., 1.5, color);
            draw_triangle_lines(
                c + vec2(-q * 0.5, q * 0.5),
                c + vec2(q * 0.5, q * 0.5),
                c + vec2(0., -q * 0.5),
                1.5,
                color,
            );
        }
        Kind::Generator => {
            draw_circle_lines(c.x, c.y, q, 1.6, color);
            draw_line(c.x + q * 0.3, c.y - q * 0.7, c.x - q * 0.3, c.y, 2., color);
            draw_line(c.x - q * 0.3, c.y, c.x + q * 0.3, c.y, 2., color);
            draw_line(c.x + q * 0.3, c.y, c.x - q * 0.3, c.y + q * 0.7, 2., color);
        }
        Kind::Storage => {
            draw_rectangle_lines(c.x - q, c.y - q, q * 2., q * 2., 1.6, color);
            for i in -1..=1 {
                draw_line(
                    c.x - q * 0.6,
                    c.y + i as f32 * q * 0.5,
                    c.x + q * 0.6,
                    c.y + i as f32 * q * 0.5,
                    1.,
                    color,
                );
            }
        }
        Kind::Assembler => {
            draw_poly_lines(c.x, c.y, 6, q, 30., 1.6, color);
            draw_circle_lines(c.x, c.y, q * 0.35, 1.5, color);
        }
        Kind::Portal => {
            draw_circle_lines(c.x, c.y, q, 1.5, color);
            draw_circle_lines(c.x, c.y, q * 0.6, 1., color);
            draw_line(c.x - q * 1.2, c.y, c.x - q * 0.4, c.y, 1.5, color);
            draw_line(c.x + q * 0.4, c.y, c.x + q * 1.2, c.y, 1.5, color);
        }
    }
}
impl App {
    fn cmd(&mut self, c: Command) {
        let result = self.game.command(c);
        match result {
            Ok(s) => self.message(s),
            Err(e) => self.message(format!("! {e}")),
        }
    }
    fn message(&mut self, s: impl Into<String>) {
        self.toast = s.into();
        self.toast_until = get_time() + 5.;
    }
    fn persist(&mut self) {
        match save::save(&self.game, &save::slot_path(self.slot)) {
            Ok(()) => self.message(format!("Universe saved to slot {}", self.slot)),
            Err(e) => self.message(format!("Save failed: {e}")),
        }
    }
    fn load(&mut self) {
        match save::load(&save::slot_path(self.slot)) {
            Ok((g, backup)) => {
                self.game = g;
                self.title = false;
                self.overlay = Overlay::None;
                self.tool = None;
                self.selected = None;
                self.acc = 0.;
                self.message(if backup {
                    "Recovered backup save"
                } else {
                    "Universe loaded"
                });
            }
            Err(e) => self.message(e),
        }
    }
    fn observe(&mut self, w: Option<usize>) {
        self.cmd(Command::Observe(w));
        self.selected = None;
        self.design.selection = None;
        self.design.drag = None;
        self.last_drag = None;
    }
    fn tile(&self) -> Option<usize> {
        let m = mouse();
        if !MAP.contains(m) {
            return None;
        }
        let p = (m - vec2(MAP.x + MAP.w / 2., MAP.y + MAP.h / 2.)) / self.zoom + self.camera;
        let (x, y) = (p.x.floor() as i32, p.y.floor() as i32);
        if x < 0 || y < 0 || x >= SIZE as i32 || y >= SIZE as i32 {
            None
        } else {
            Some(y as usize * SIZE + x as usize)
        }
    }
    fn input(&mut self) {
        if is_key_pressed(KeyCode::F11) {
            self.fullscreen = !self.fullscreen;
            set_fullscreen(self.fullscreen);
        }
        if self.title && is_key_pressed(KeyCode::Escape) {
            macroquad::miniquad::window::request_quit();
            return;
        }

        if is_key_pressed(KeyCode::Escape) {
            if self.overlay != Overlay::None {
                self.overlay = Overlay::None;
            } else if self.tool.is_some() || self.demolish {
                self.tool = None;
                self.demolish = false;
            } else {
                self.overlay = Overlay::Menu;
            }
            self.acc = 0.;
        }
        if is_key_pressed(KeyCode::F1) {
            self.overlay = if self.overlay == Overlay::Guide {
                Overlay::None
            } else {
                Overlay::Guide
            };
        }
        if self.overlay != Overlay::None || self.title {
            return;
        }
        if is_key_pressed(KeyCode::F5) {
            self.persist();
        }
        if is_key_pressed(KeyCode::F9) {
            self.load();
        }
        if is_key_pressed(KeyCode::Space) {
            self.cmd(Command::Pause);
            self.acc = 0.;
        }
        if is_key_pressed(KeyCode::Tab) {
            let n = match self.game.observed {
                Some(0) => Some(1),
                Some(_) => None,
                None => Some(0),
            };
            self.observe(n);
        }
        if is_key_pressed(KeyCode::T) {
            self.overlay = Overlay::Research;
        }
        let control = is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
        if is_key_pressed(KeyCode::B) {
            self.overlay = Overlay::Blueprints;
        }
        if is_key_pressed(KeyCode::F2) {
            self.overlay = Overlay::Catalog;
            self.design.search.clear();
        }
        if control && is_key_pressed(KeyCode::C) {
            self.capture_selection();
            return;
        }
        if control
            && is_key_pressed(KeyCode::V)
            && let Some(b) = self.game.blueprints.get(self.design.index).cloned()
        {
            self.design.preview = Some(b);
            self.tool = None;
            self.design.selection = None;
        }
        if is_key_pressed(KeyCode::H)
            && let Some(ref mut b) = self.design.preview
        {
            b.mirror_x();
        }
        if is_key_pressed(KeyCode::V)
            && !control
            && let Some(ref mut b) = self.design.preview
        {
            b.mirror_y();
        }
        if is_key_pressed(KeyCode::C) && !control {
            self.overlay = Overlay::Contracts;
        }
        if is_key_pressed(KeyCode::E) {
            self.overlay = Overlay::Cargo;
        }
        if is_key_pressed(KeyCode::G) {
            self.grid = !self.grid;
        }
        if is_key_pressed(KeyCode::Delete) && self.design.selection.is_some() {
            if let Some(w) = self.game.observed {
                self.cmd(Command::DemolishArea {
                    world: w,
                    positions: self.selection_positions(),
                });
                self.design.selection = None;
            }
            return;
        }
        if is_key_pressed(KeyCode::Delete) || is_key_pressed(KeyCode::X) {
            self.demolish = !self.demolish;
            self.tool = None;
        }
        if is_key_pressed(KeyCode::Z)
            && (is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl))
        {
            self.cmd(Command::Undo);
        }
        for (i, key) in [
            KeyCode::Key1,
            KeyCode::Key2,
            KeyCode::Key3,
            KeyCode::Key4,
            KeyCode::Key5,
            KeyCode::Key6,
            KeyCode::Key7,
            KeyCode::Key8,
            KeyCode::Key9,
        ]
        .into_iter()
        .enumerate()
        {
            if is_key_pressed(key) {
                self.tool = Some(KINDS[i]);
                self.design.copied = None;
                self.design.preview = None;
                self.demolish = false;
            }
        }
        if is_key_pressed(KeyCode::R) {
            if let Some(ref mut b) = self.design.preview {
                b.rotate();
            } else if self.design.selection.is_some() {
                if let Some(w) = self.game.observed {
                    self.cmd(Command::RotateArea {
                        world: w,
                        positions: self.selection_positions(),
                    });
                }
            } else if self.tool.is_some() {
                self.dir = (self.dir + 1) % 4;
            } else if let (Some(w), Some(p)) = (self.game.observed, self.selected) {
                self.cmd(Command::Rotate { world: w, pos: p });
            }
        }
        if is_key_pressed(KeyCode::Q)
            && let (Some(w), Some(p)) = (self.game.observed, self.selected)
            && let Some(b) = self.game.worlds[w].buildings.get(&p)
        {
            self.tool = Some(b.kind);
            self.dir = b.dir;
            self.design.copied = Some(absence::blueprint::Settings::capture(b, &self.game));
        }
        if is_mouse_button_pressed(MouseButton::Right) {
            self.tool = None;
            self.design.preview = None;
            self.design.selection = None;
            self.design.armed = false;
            self.demolish = false;
        }
        let dt = get_frame_time().min(0.05);
        let pan = dt * 420. / self.zoom;
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
            self.camera.x -= pan;
        }
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
            self.camera.x += pan;
        }
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
            self.camera.y -= pan;
        }
        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
            self.camera.y += pan;
        }
        if MAP.contains(mouse()) {
            let (_, dy) = mouse_wheel();
            self.zoom = (self.zoom + dy * 2.).clamp(12., 48.);
        }
        self.camera = self.camera.clamp(vec2(5., 5.), vec2(59., 59.));
        if let (Some(w), Some(p)) = (self.game.observed, self.tile()) {
            if is_mouse_button_pressed(MouseButton::Left)
                && (self.design.armed
                    || is_key_down(KeyCode::LeftShift)
                    || is_key_down(KeyCode::RightShift))
            {
                self.design.drag = Some(p);
                self.design.selection = Some((p, p));
                self.design.preview = None;
                self.tool = None;
                return;
            }
            if let Some(start) = self.design.drag {
                self.design.selection = Some((start, p));
                if !is_mouse_button_down(MouseButton::Left) {
                    self.design.drag = None;
                    self.design.armed = false;
                }
                return;
            }
            if is_mouse_button_pressed(MouseButton::Left)
                && let Some(b) = self.design.preview.clone()
            {
                self.cmd(Command::PlaceBlueprint {
                    world: w,
                    pos: p,
                    blueprint: b,
                });
                return;
            }
        }
        if let (Some(w), Some(p)) = (self.game.observed, self.tile()) {
            if is_mouse_button_pressed(MouseButton::Left) {
                if self.demolish {
                    self.cmd(Command::Demolish { world: w, pos: p });
                    self.selected = None;
                } else if let Some(k) = self.tool {
                    if is_key_down(KeyCode::LeftAlt) || is_key_down(KeyCode::RightAlt) {
                        self.cmd(Command::Replace {
                            world: w,
                            pos: p,
                            kind: k,
                        });
                        return;
                    }
                    if let Some(settings) = self.design.copied.clone() {
                        let b = absence::blueprint::Blueprint {
                            version: 1,
                            name: "Copied structure".into(),
                            description: String::new(),
                            category: "Clipboard".into(),
                            width: 1,
                            height: 1,
                            entries: vec![absence::blueprint::Entry {
                                x: 0,
                                y: 0,
                                kind: k,
                                dir: self.dir,
                                settings,
                            }],
                        };
                        self.cmd(Command::PlaceBlueprint {
                            world: w,
                            pos: p,
                            blueprint: b,
                        });
                        return;
                    }
                    self.cmd(Command::Build {
                        world: w,
                        pos: p,
                        kind: k,
                        dir: self.dir,
                    });
                    self.last_drag = Some(p);
                } else {
                    self.design.selection = None;
                    self.selected = Some(p);
                }
            } else if is_mouse_button_down(MouseButton::Left)
                && self.tool.is_some()
                && self.last_drag != Some(p)
            {
                let start = self.last_drag.unwrap_or(p);
                let (mut x, mut y) = (start % SIZE, start / SIZE);
                let (tx, ty) = (p % SIZE, p / SIZE);
                let mut attempts = 0;
                let mut entries = vec![];
                let ox = (start % SIZE).min(tx);
                let oy = (start / SIZE).min(ty);
                while (x, y) != (tx, ty) && attempts < 128 {
                    if x < tx {
                        x += 1;
                    } else if x > tx {
                        x -= 1;
                    } else if y < ty {
                        y += 1;
                    } else {
                        y -= 1;
                    }
                    let q = y * SIZE + x;
                    if !self.game.worlds[w].buildings.contains_key(&q) {
                        entries.push(absence::blueprint::Entry {
                            x: x - ox,
                            y: y - oy,
                            kind: self.tool.unwrap(),
                            dir: self.dir,
                            settings: self.design.copied.clone().unwrap_or_else(|| {
                                absence::blueprint::Settings {
                                    recipe: match self.tool.unwrap() {
                                        Kind::Furnace => Some("alloy".into()),
                                        Kind::Assembler => Some("conductors".into()),
                                        _ => None,
                                    },
                                    ..Default::default()
                                }
                            }),
                        });
                    }
                    attempts += 1;
                }
                if !entries.is_empty() {
                    let blueprint = absence::blueprint::Blueprint {
                        version: 1,
                        name: "Construction segment".into(),
                        description: String::new(),
                        category: "Clipboard".into(),
                        width: (start % SIZE).abs_diff(tx) + 1,
                        height: (start / SIZE).abs_diff(ty) + 1,
                        entries,
                    };
                    self.cmd(Command::PlaceBlueprint {
                        world: w,
                        pos: oy * SIZE + ox,
                        blueprint,
                    });
                }
                self.last_drag = Some(p);
            }
        }
        if is_key_pressed(KeyCode::F)
            && let Some(w) = self.game.observed
            && let Some(p) = self.selected.or_else(|| self.tile())
        {
            self.cmd(Command::Harvest { world: w, pos: p });
        }
        if !is_mouse_button_down(MouseButton::Left) {
            self.last_drag = None;
        }
    }
    fn top(&mut self) {
        draw_rectangle(0., 0., W, 72., PANEL);
        draw_rectangle(20., 21., 27., 27., Color::new(0.10, 0.22, 0.20, 1.));
        draw_circle_lines(33.5, 34.5, 8., 1.6, TEAL);
        draw_line(29., 34.5, 38., 34.5, 1., TEAL);
        text(&self.font, "ABSENCE", 59., 35., 22, INK);
        label(&self.font, "THE UNOBSERVED", 60., 53.);
        label(
            &self.font,
            &format!("UNIVERSE {:05}", self.game.seed),
            270.,
            30.,
        );
        text(
            &self.font,
            &format!(
                "EPOCH 01 / {}",
                if self.game.portals {
                    "INTERCONNECTION"
                } else {
                    "AWAKENING"
                }
            ),
            270.,
            50.,
            12,
            TEAL,
        );
        if button(
            &self.font,
            if self.game.paused {
                "II PAUSED"
            } else {
                "|> RUNNING"
            },
            Rect::new(650., 20., 113., 33.),
            !self.game.paused,
        ) {
            self.cmd(Command::Pause);
            self.acc = 0.;
        }
        if button(
            &self.font,
            if self.game.step_mode {
                "STEP MODE"
            } else {
                "CONTINUOUS"
            },
            Rect::new(773., 20., 119., 33.),
            self.game.step_mode,
        ) {
            self.cmd(Command::StepMode);
            self.acc = 0.;
        }
        if button(
            &self.font,
            &format!("{}x", self.speed),
            Rect::new(902., 20., 53., 33.),
            false,
        ) {
            self.speed = match self.speed {
                1 => 4,
                4 => 16,
                _ => 1,
            };
        }
        if button(&self.font, "+10s", Rect::new(965., 20., 63., 33.), false) {
            if self.game.step_mode {
                if self.game.paused {
                    self.message("Resume the universe before advancing ticks");
                } else {
                    self.game.advance(100);
                    self.message("Advanced 100 global ticks");
                }
            } else {
                self.message("Switch to Step mode to advance a fixed number of ticks");
            }
        }
        if button(
            &self.font,
            "RESEARCH [T]",
            Rect::new(1054., 20., 136., 33.),
            false,
        ) {
            self.overlay = Overlay::Research;
        }
        if button(
            &self.font,
            "SAVE [F5]",
            Rect::new(1200., 20., 111., 33.),
            false,
        ) {
            self.persist();
        }
        if button(&self.font, "MENU", Rect::new(1321., 20., 97., 33.), false) {
            self.overlay = Overlay::Menu;
        }
        line(0., 71., W);
    }
    fn sidebar(&mut self) {
        draw_rectangle(0., 72., 248., 804., PANEL);
        draw_line(247., 72., 247., 876., 1., EDGE);
        label(&self.font, "SPACES / 02", 22., 101.);
        text(
            &self.font,
            "Your attention is a force.",
            22.,
            123.,
            11,
            MUTED,
        );
        for w in 0..2 {
            let y = 145. + w as f32 * 159.;
            let active = self.game.observed == Some(w);
            let r = Rect::new(20., y, 207., 142.);
            draw_rectangle(
                r.x,
                r.y,
                r.w,
                r.h,
                if active {
                    Color::new(0.06, 0.14, 0.14, 1.)
                } else {
                    BG
                },
            );
            box_border(r, if active { TEAL } else { EDGE });
            if active {
                draw_rectangle(r.x, r.y, 3., r.h, TEAL);
            }
            draw_circle_lines(55., y + 34., 16., 1., if active { TEAL } else { AMBER });
            draw_ellipse_lines(
                55.,
                y + 34.,
                23.,
                7.,
                -25.,
                1.,
                if active { TEAL } else { AMBER },
            );
            text(
                &self.font,
                &self.game.worlds[w].name.to_uppercase(),
                87.,
                y + 31.,
                17,
                INK,
            );
            label(
                &self.font,
                &format!(
                    "SMELT {}x / SOLAR {}",
                    self.game.worlds[w].profile.smelting, self.game.worlds[w].profile.solar
                ),
                87.,
                y + 49.,
            );
            text(
                &self.font,
                if active {
                    "[ HELD IN OBSERVATION ]"
                } else if self.game.paused {
                    "[ GLOBALLY PAUSED ]"
                } else {
                    "[ UNOBSERVED / ACTIVE ]"
                },
                33.,
                y + 80.,
                11,
                if active { TEAL } else { AMBER },
            );
            label(
                &self.font,
                &format!(
                    "{:04} ticks   {} structures",
                    self.game.worlds[w].ticks,
                    self.game.worlds[w].buildings.len()
                ),
                33.,
                y + 102.,
            );
            label(
                &self.font,
                &format!(
                    "Power {:02}/{:02}  Alloy {:03}",
                    self.game.worlds[w].demand,
                    self.game.worlds[w].supply,
                    self.game.worlds[w].produced.get(Resource::Alloy)
                ),
                33.,
                y + 122.,
            );
            if r.contains(mouse())
                && !UI_BLOCKED.load(std::sync::atomic::Ordering::Relaxed)
                && is_mouse_button_pressed(MouseButton::Left)
            {
                self.observe(Some(w));
            }
        }
        if button(
            &self.font,
            "RELEASE OBSERVATION",
            Rect::new(20., 477., 207., 35.),
            self.game.observed.is_none(),
        ) {
            self.observe(None);
        }
        label(&self.font, "PASSIVE TELEMETRY", 22., 553.);
        let other = self.game.observed.map_or(0, |w| 1 - w);
        let world = &self.game.worlds[other];
        text(
            &self.font,
            &format!("{} / live signal", world.name),
            22.,
            578.,
            13,
            INK,
        );
        let color = if world.supply < world.demand {
            AMBER
        } else {
            TEAL
        };
        label(&self.font, "GRID LOAD", 22., 606.);
        text(
            &self.font,
            &format!("{} / {}", world.demand, world.supply),
            154.,
            606.,
            12,
            color,
        );
        draw_rectangle(22., 618., 204., 4., EDGE);
        if world.supply > 0 {
            draw_rectangle(
                22.,
                618.,
                204. * (world.demand as f32 / world.supply as f32).min(1.),
                4.,
                color,
            );
        }
        label(&self.font, "PORTAL TRANSIT", 22., 652.);
        text(
            &self.font,
            &format!("{:02} items", self.game.shipments.len()),
            145.,
            652.,
            12,
            INK,
        );
        label(&self.font, "TOTAL DELIVERED", 22., 680.);
        text(
            &self.font,
            &format!("{:02}", self.game.delivered),
            195.,
            680.,
            12,
            TEAL,
        );
        line(22., 706., 204.);
        label(
            &self.font,
            &format!("SURVEY {:02} / COMMISSIONS", self.game.survey + 1),
            22.,
            733.,
        );
        if button(
            &self.font,
            "COMMISSION BOARD [C]",
            Rect::new(20., 749., 207., 34.),
            false,
        ) {
            self.overlay = Overlay::Contracts;
        }
        label(&self.font, "Make the first connection.", 22., 810.);
        if button(
            &self.font,
            "FIELD GUIDE [F1]",
            Rect::new(20., 831., 207., 28.),
            false,
        ) {
            self.overlay = Overlay::Guide;
        }
    }
    fn map(&mut self) {
        draw_rectangle(MAP.x, 72., MAP.w, 42., Color::new(0.035, 0.065, 0.08, 1.));
        let Some(w) = self.game.observed else {
            self.network();
            return;
        };
        label(
            &self.font,
            &format!(
                "OBSERVATION FIELD / {}",
                self.game.worlds[w].name.to_uppercase()
            ),
            268.,
            98.,
        );
        text(&self.font, "II  LOCAL TIME HELD", 961., 98., 11, TEAL);
        draw_rectangle(MAP.x, MAP.y, MAP.w, MAP.h, BG);
        let world = &self.game.worlds[w];
        let origin = vec2(MAP.x + MAP.w / 2., MAP.y + MAP.h / 2.) - self.camera * self.zoom;
        let min_x = ((MAP.x - origin.x) / self.zoom).floor().max(0.) as usize;
        let max_x = (((MAP.right() - origin.x) / self.zoom).ceil() as usize).min(SIZE);
        let min_y = ((MAP.y - origin.y) / self.zoom).floor().max(0.) as usize;
        let max_y = (((MAP.bottom() - origin.y) / self.zoom).ceil() as usize).min(SIZE);
        for y in min_y..max_y {
            for x in min_x..max_x {
                let p = y * SIZE + x;
                let sx = origin.x + x as f32 * self.zoom;
                let sy = origin.y + y as f32 * self.zoom;
                if sx < MAP.x
                    || sy < MAP.y
                    || sx + self.zoom > MAP.right()
                    || sy + self.zoom > MAP.bottom()
                {
                    continue;
                }
                let shade = world.terrain[p];
                if shade > 0 {
                    draw_rectangle(
                        sx + 1.,
                        sy + 1.,
                        self.zoom - 2.,
                        self.zoom - 2.,
                        if shade == 1 {
                            Color::new(0.038, 0.065, 0.078, 1.)
                        } else {
                            Color::new(0.054, 0.083, 0.089, 1.)
                        },
                    );
                }
                if self.grid {
                    draw_rectangle_lines(
                        sx,
                        sy,
                        self.zoom,
                        self.zoom,
                        0.5,
                        Color::new(0.075, 0.12, 0.135, 0.55),
                    );
                }
                if x % 8 == 0 && y % 8 == 0 {
                    draw_line(sx - 2., sy, sx + 2., sy, 1., EDGE);
                    draw_line(sx, sy - 2., sx, sy + 2., 1., EDGE);
                }
                if let Some(d) = &world.deposits[p]
                    && d.amount > 0
                {
                    let col = resource_color(d.resource);
                    draw_rectangle(
                        sx + 1.,
                        sy + 1.,
                        self.zoom - 2.,
                        self.zoom - 2.,
                        Color::new(col.r * 0.14, col.g * 0.14, col.b * 0.14, 1.),
                    );
                    if self.zoom >= 20. {
                        draw_poly_lines(
                            sx + self.zoom / 2.,
                            sy + self.zoom / 2.,
                            4,
                            self.zoom * 0.29,
                            0.,
                            1.,
                            Color::new(col.r * 0.6, col.g * 0.6, col.b * 0.6, 1.),
                        );
                        if self.zoom >= 27. {
                            text(
                                &self.font,
                                d.resource.symbol(),
                                sx + 5.,
                                sy + self.zoom * 0.67,
                                10,
                                col,
                            );
                        }
                    } else {
                        draw_circle(sx + self.zoom / 2., sy + self.zoom / 2., 2., col);
                    }
                }
                if let Some(b) = world.buildings.get(&p) {
                    draw_rectangle(sx + 1., sy + 1., self.zoom - 2., self.zoom - 2., PANEL);
                    let col = match b.kind {
                        Kind::Furnace => AMBER,
                        Kind::Portal => Color::new(0.72, 0.62, 0.97, 1.),
                        _ => TEAL,
                    };
                    draw_rectangle_lines(
                        sx + 1.,
                        sy + 1.,
                        self.zoom - 2.,
                        self.zoom - 2.,
                        1.,
                        Color::new(col.r * 0.55, col.g * 0.55, col.b * 0.55, 1.),
                    );
                    icon(
                        b.kind,
                        vec2(sx + self.zoom / 2., sy + self.zoom / 2.),
                        self.zoom * 0.82,
                        col,
                        b.dir,
                    );
                    if !matches!(b.kind, Kind::Generator | Kind::Conveyor | Kind::Solar) {
                        let dir = match b.dir {
                            0 => vec2(1., 0.),
                            1 => vec2(0., 1.),
                            2 => vec2(-1., 0.),
                            _ => vec2(0., -1.),
                        };
                        let c = vec2(sx + self.zoom / 2., sy + self.zoom / 2.)
                            + dir * (self.zoom / 2. - 2.);
                        draw_circle(c.x, c.y, 1.6, INK);
                    }
                    if b.output.total() > 0 {
                        draw_circle(
                            sx + 4.,
                            sy + self.zoom - 4.,
                            2.2,
                            resource_color(b.output.first().unwrap()),
                        );
                    }
                }
                if self.selected == Some(p) {
                    draw_rectangle_lines(sx - 1., sy - 1., self.zoom + 2., self.zoom + 2., 2., INK);
                }
            }
        }
        self.construction_overlay(origin);
        // Deposit names remain legible when zoomed out.
        for patch in &world.landmarks {
            let (x, y, r) = (patch.x as f32 + 0.5, patch.y as f32 - 3.8, patch.resource);
            let name = r.singular().to_uppercase();
            let v = origin + vec2(x, y) * self.zoom;
            if v.x > MAP.x + 15.
                && v.x < MAP.right() - 120.
                && v.y > MAP.y + 20.
                && v.y < MAP.bottom() - 30.
            {
                label(&self.font, &name, v.x, v.y);
                draw_line(v.x, v.y + 5., v.x + 45., v.y + 5., 1., resource_color(r));
            }
        }
        if let Some(p) = self.tile() {
            let v = origin + vec2((p % SIZE) as f32, (p / SIZE) as f32) * self.zoom;
            if v.x >= MAP.x
                && v.y >= MAP.y
                && v.x + self.zoom <= MAP.right()
                && v.y + self.zoom <= MAP.bottom()
            {
                box_border(
                    Rect::new(v.x, v.y, self.zoom, self.zoom),
                    if self.demolish { AMBER } else { TEAL },
                );
                if let Some(k) = self.tool {
                    icon(
                        k,
                        v + Vec2::splat(self.zoom / 2.),
                        self.zoom * 0.8,
                        TEAL,
                        self.dir,
                    );
                }
            }
        }
        draw_rectangle(
            268.,
            MAP.bottom() - 63.,
            427.,
            44.,
            Color::new(0.035, 0.075, 0.085, 0.96),
        );
        draw_rectangle(268., MAP.bottom() - 63., 2., 44., TEAL);
        text(
            &self.font,
            "TIME IS STILL HERE.",
            282.,
            MAP.bottom() - 44.,
            12,
            TEAL,
        );
        label(
            &self.font,
            "Build in stillness. Switch spaces to begin production.",
            282.,
            MAP.bottom() - 28.,
        );
        label(
            &self.font,
            &format!("64 x 64  /  ZOOM {:.0}%", self.zoom / 24. * 100.),
            924.,
            MAP.bottom() - 19.,
        );
    }
    fn network(&mut self) {
        label(&self.font, "UNIVERSE / PASSIVE TELEMETRY", 268., 98.);
        text(&self.font, "BOTH SPACES UNOBSERVED", 906., 98., 11, AMBER);
        draw_rectangle(MAP.x, MAP.y, MAP.w, MAP.h, BG);
        let centers = [vec2(501., 350.), vec2(900., 350.)];
        draw_line(centers[0].x + 80., 350., centers[1].x - 80., 350., 1., EDGE);
        for (w, c) in centers.into_iter().enumerate() {
            for rad in [62., 76., 90.] {
                draw_circle_lines(c.x, c.y, rad, 1., if rad == 62. { TEAL } else { EDGE });
            }
            draw_ellipse_lines(c.x, c.y, 112., 27., -28., 1., EDGE);
            text(
                &self.font,
                &self.game.worlds[w].name.to_uppercase(),
                c.x - 40.,
                c.y + 5.,
                18,
                INK,
            );
            label(
                &self.font,
                &format!("{:06} LOCAL TICKS", self.game.worlds[w].ticks),
                c.x - 65.,
                c.y + 132.,
            );
            label(
                &self.font,
                &format!(
                    "{} ALLOY / {} CIRCUITS",
                    self.game.worlds[w].produced.get(Resource::Alloy),
                    self.game.worlds[w].produced.get(Resource::Circuit)
                ),
                c.x - 78.,
                c.y + 157.,
            );
            if button(
                &self.font,
                "OBSERVE / FREEZE",
                Rect::new(c.x - 92., c.y + 184., 184., 36.),
                false,
            ) {
                self.observe(Some(w));
            }
        }
        text(
            &self.font,
            "THE UNIVERSE DOES NOT NEED YOUR GAZE.",
            391.,
            626.,
            16,
            TEAL,
        );
        label(
            &self.font,
            "Telemetry reports quantities without directly observing a space.",
            411.,
            655.,
        );
    }
    fn inspector(&mut self) {
        draw_rectangle(1148., 72., 292., 804., PANEL);
        draw_line(1148., 72., 1148., 876., 1., EDGE);
        label(&self.font, "INSPECTOR", 1170., 101.);
        if let (Some(w), Some(p)) = (self.game.observed, self.selected) {
            text(
                &self.font,
                &format!("TILE {:02} : {:02}", p % SIZE, p / SIZE),
                1170.,
                132.,
                16,
                INK,
            );
            line(1170., 150., 248.);
            if let Some(b) = self.game.worlds[w].buildings.get(&p).cloned() {
                icon(b.kind, vec2(1191., 185.), 35., TEAL, b.dir);
                text(&self.font, b.kind.name(), 1220., 182., 17, INK);
                text(&self.font, "II Observation freeze", 1170., 222., 12, TEAL);
                label(
                    &self.font,
                    &format!("LAST TICK: {}", b.status.name()),
                    1170.,
                    246.,
                );
                let y = wrapped(
                    &self.font,
                    b.kind.description(),
                    1170.,
                    275.,
                    245.,
                    12,
                    MUTED,
                );
                label(
                    &self.font,
                    &format!(
                        "INPUT {}/{}  OUTPUT {}/{}",
                        b.input.total(),
                        b.kind.capacity(),
                        b.output.total(),
                        b.kind.capacity()
                    ),
                    1170.,
                    y + 8.,
                );
                let mut yy = y + 34.;
                for r in RESOURCES {
                    let a = b.input.get(r);
                    let o = b.output.get(r);
                    if a + o > 0 {
                        text(
                            &self.font,
                            &format!("{}  {:02} in / {:02} out", r.name(), a, o),
                            1170.,
                            yy,
                            12,
                            resource_color(r),
                        );
                        yy += 22.;
                    }
                }
                if b.kind == Kind::Solar {
                    label(
                        &self.font,
                        &format!(
                            "STARLIGHT OUTPUT: {} POWER",
                            self.game.worlds[w].profile.solar
                        ),
                        1170.,
                        yy,
                    );
                    yy += 25.;
                }
                if b.kind == Kind::Generator {
                    label(
                        &self.font,
                        &format!("FUEL RESERVE {} energy", b.fuel),
                        1170.,
                        yy,
                    );
                    yy += 22.;
                }
                if matches!(b.kind, Kind::Assembler | Kind::Furnace) {
                    let recipe = &self.game.recipes[b.recipe];
                    label(
                        &self.font,
                        &format!("CYCLE {} / {} TICKS", b.progress, recipe.ticks),
                        1170.,
                        yy,
                    );
                    yy += 22.;
                    {
                        for ri in 0..self.game.recipes.len() {
                            let r = &self.game.recipes[ri];
                            if r.machine != b.kind {
                                continue;
                            }
                            if button(
                                &self.font,
                                &r.name,
                                Rect::new(1170., yy, 248., 30.),
                                b.recipe == ri,
                            ) {
                                self.cmd(Command::Recipe {
                                    world: w,
                                    pos: p,
                                    recipe: ri,
                                });
                            }
                            yy += 37.;
                        }
                    }
                }
                label(&self.font, "LOAD FROM CARGO / UP TO 10", 1170., yy + 8.);
                yy += 21.;
                for r in RESOURCES {
                    if b.accepts(r, &self.game.recipes) && self.game.cargo.get(r) > 0 {
                        if button(
                            &self.font,
                            &format!("+ {} ({})", r.name(), self.game.cargo.get(r)),
                            Rect::new(1170., yy, 248., 27.),
                            false,
                        ) {
                            self.cmd(Command::Load {
                                world: w,
                                pos: p,
                                resource: r,
                            });
                        }
                        yy += 32.;
                        if yy > if b.kind == Kind::Portal { 550. } else { 665. } {
                            break;
                        }
                    }
                }
                if b.kind == Kind::Splitter
                    && button(
                        &self.font,
                        &format!("FORWARD: {}", b.filter.map_or("BALANCE", |r| r.name())),
                        Rect::new(1170., yy, 248., 30.),
                        false,
                    )
                {
                    let next = b.filter.map_or(Some(RESOURCES[0]), |r| {
                        RESOURCES.get(r as usize + 1).copied()
                    });
                    self.cmd(Command::Filter {
                        world: w,
                        pos: p,
                        resource: next,
                    });
                }
                if b.kind == Kind::Portal {
                    let target_w = 1 - w;
                    let targets: Vec<(usize, u64)> = self.game.worlds[target_w]
                        .buildings
                        .iter()
                        .filter(|(_, b)| b.kind == Kind::Portal)
                        .map(|(&p, b)| (p, b.id))
                        .collect();
                    if button(
                        &self.font,
                        "LINK: NEXT PORTAL",
                        Rect::new(1170., yy, 248., 29.),
                        b.destination.is_some(),
                    ) {
                        if targets.is_empty() {
                            self.message("Build a portal in the other world first");
                        } else {
                            let idx = b
                                .destination
                                .and_then(|(_, _, id)| targets.iter().position(|(_, t)| *t == id))
                                .map_or(0, |i| (i + 1) % targets.len());
                            self.cmd(Command::Link {
                                world: w,
                                pos: p,
                                target_world: target_w,
                                target_pos: targets[idx].0,
                            });
                        }
                    }
                    yy += 35.;
                    if let Some((tw, tp, _)) = b.destination {
                        label(
                            &self.font,
                            &format!(
                                "TO {} / {}:{}",
                                self.game.worlds[tw].name,
                                tp % SIZE,
                                tp / SIZE
                            ),
                            1170.,
                            yy + 7.,
                        );
                        yy += 24.;
                    }
                    if button(
                        &self.font,
                        &format!("FILTER: {}", b.filter.map_or("ALL", |r| r.name())),
                        Rect::new(1170., yy, 248., 29.),
                        false,
                    ) {
                        let next = b.filter.map_or(Some(RESOURCES[0]), |r| {
                            RESOURCES.get(r as usize + 1).copied()
                        });
                        self.cmd(Command::Filter {
                            world: w,
                            pos: p,
                            resource: next,
                        });
                    }
                }
                if button(
                    &self.font,
                    "COLLECT UP TO 10",
                    Rect::new(1170., 748., 248., 30.),
                    false,
                ) {
                    self.cmd(Command::Collect { world: w, pos: p });
                }
                if button(
                    &self.font,
                    "ROTATE [R]",
                    Rect::new(1170., 785., 120., 29.),
                    false,
                ) {
                    self.cmd(Command::Rotate { world: w, pos: p });
                }
                if button(
                    &self.font,
                    "DISMANTLE",
                    Rect::new(1298., 785., 120., 29.),
                    false,
                ) {
                    self.cmd(Command::Demolish { world: w, pos: p });
                    self.selected = None;
                }
            } else if let Some(d) = self.game.worlds[w].deposits[p].clone() {
                text(
                    &self.font,
                    d.resource.name(),
                    1170.,
                    185.,
                    21,
                    resource_color(d.resource),
                );
                text(
                    &self.font,
                    &format!("{} units remaining", d.amount),
                    1170.,
                    217.,
                    13,
                    INK,
                );
                wrapped(
                    &self.font,
                    "Build an Extractor here, or collect a small batch by hand. Automated extraction requires power.",
                    1170.,
                    253.,
                    248.,
                    13,
                    MUTED,
                );
                if button(
                    &self.font,
                    "HAND EXTRACT 3 [F]",
                    Rect::new(1170., 372., 248., 35.),
                    false,
                ) {
                    self.cmd(Command::Harvest { world: w, pos: p });
                }
            } else {
                wrapped(
                    &self.font,
                    "Empty terrain. Choose a structure from the construction bar below.",
                    1170.,
                    186.,
                    248.,
                    14,
                    MUTED,
                );
            }
            return;
        }
        text(&self.font, "THE FIRST SIGNAL", 1170., 138., 17, INK);
        wrapped(
            &self.font,
            "Create a self-sustaining connection between two silent worlds.",
            1170.,
            169.,
            245.,
            13,
            MUTED,
        );
        line(1170., 231., 248.);
        label(&self.font, "ENGINEERING OBJECTIVES", 1170., 258.);
        let has = |k: Kind| {
            self.game
                .worlds
                .iter()
                .any(|w| w.buildings.values().any(|b| b.kind == k))
        };
        let alloy: u32 = self
            .game
            .worlds
            .iter()
            .map(|w| w.produced.get(Resource::Alloy))
            .sum();
        let circuits: u32 = self
            .game
            .worlds
            .iter()
            .map(|w| w.produced.get(Resource::Circuit))
            .sum();
        let steps = [
            (
                has(Kind::Generator),
                "01",
                "Establish power",
                "Build a Generator. Load Carbon.",
            ),
            (
                has(Kind::Extractor) && has(Kind::Furnace),
                "02",
                "Refine the raw world",
                "Extractor > belt > Furnace.",
            ),
            (
                alloy >= 5,
                "03",
                "Leave to let it work",
                "Produce 5 Alloy while absent.",
            ),
            (
                self.game.electronics,
                "04",
                "Discover electronics",
                "Open Research. Fabricate Circuits.",
            ),
            (
                self.game.portals,
                "05",
                "Bridge two spaces",
                "Make 4 Circuits. Discover portals.",
            ),
            (
                self.game.objective_complete(),
                "06",
                "The first connection",
                "20 deliveries. 5 Alloy in each world.",
            ),
        ];
        for (i, (done, n, title, sub)) in steps.iter().enumerate() {
            let y = 292. + i as f32 * 76.;
            text(
                &self.font,
                if *done { "OK" } else { n },
                1170.,
                y,
                13,
                if *done { TEAL } else { MUTED },
            );
            text(
                &self.font,
                title,
                1200.,
                y,
                12,
                if *done { TEAL } else { INK },
            );
            wrapped(&self.font, sub, 1200., y + 22., 214., 11, MUTED);
        }
        if self.game.objective_complete() {
            text(&self.font, "SIGNAL ESTABLISHED.", 1170., 788., 16, TEAL);
            wrapped(
                &self.font,
                "Commission board open [C].",
                1170.,
                812.,
                240.,
                12,
                MUTED,
            );
        } else {
            label(
                &self.font,
                &format!("PRODUCED  {} Alloy / {} Circuits", alloy, circuits),
                1170.,
                792.,
            );
        }
        if button(
            &self.font,
            "CARGO & HANDCRAFT [E]",
            Rect::new(1170., 831., 248., 28.),
            false,
        ) {
            self.overlay = Overlay::Cargo;
        }
    }
    fn toolbar(&mut self) {
        draw_rectangle(248., 742., 900., 134., PANEL);
        line(248., 742., 900.);
        label(&self.font, "CONSTRUCTION", 268., 766.);
        label(
            &self.font,
            &format!(
                "DIRECTION: {}  /  [R] ROTATE",
                ["EAST", "SOUTH", "WEST", "NORTH"][self.dir as usize]
            ),
            558.,
            766.,
        );
        if button(
            &self.font,
            "SELECT",
            Rect::new(891., 750., 103., 25.),
            self.tool.is_none() && !self.demolish,
        ) {
            self.tool = None;
            self.demolish = false;
        }
        if button(
            &self.font,
            "X DEMOLISH",
            Rect::new(1004., 750., 123., 25.),
            self.demolish,
        ) {
            self.tool = None;
            self.demolish = !self.demolish;
        }
        for (i, k) in KINDS.into_iter().enumerate() {
            let x = 268. + i as f32 * 95.;
            let r = Rect::new(x, 787., 87., 73.);
            let active = self.tool == Some(k);
            if button(&self.font, "", r, active) {
                self.tool = Some(k);
                self.demolish = false;
            }
            label(&self.font, &format!("{}", i + 1), x + 8., 803.);
            icon(
                k,
                vec2(x + 44., 810.),
                28.,
                if active { TEAL } else { INK },
                self.dir,
            );
            text(
                &self.font,
                k.name(),
                x + 8.,
                835.,
                12,
                if active { TEAL } else { INK },
            );
            label(
                &self.font,
                &format!(
                    "{}Al{}",
                    k.cost()[0].1,
                    if k == Kind::Portal {
                        " + 5 IC"
                    } else if matches!(k, Kind::Assembler | Kind::Solar) {
                        " +4 Cu"
                    } else if k == Kind::Splitter {
                        " +1 Cu"
                    } else {
                        ""
                    }
                ),
                x + 8.,
                852.,
            );
        }
    }
    fn footer(&mut self) {
        draw_rectangle(0., 876., W, 24., Color::new(0.025, 0.055, 0.065, 1.));
        line(0., 876., W);
        label(
            &self.font,
            &format!("CARGO {:03}/160", self.game.cargo.total()),
            20.,
            892.,
        );
        let mut x = 154.;
        for r in [
            Resource::Alloy,
            Resource::Conductor,
            Resource::Circuit,
            Resource::Carbon,
        ] {
            text(
                &self.font,
                &format!("{} {:03}", r.symbol(), self.game.cargo.get(r)),
                x,
                892.,
                11,
                resource_color(r),
            );
            x += 90.;
        }
        if get_time() < self.toast_until {
            text(
                &self.font,
                &self.toast.chars().take(103).collect::<String>(),
                532.,
                892.,
                11,
                if self.toast.starts_with('!') {
                    AMBER
                } else {
                    TEAL
                },
            );
        } else {
            label(
                &self.font,
                "WASD pan   Scroll zoom   Tab switch   F1 guide",
                532.,
                892.,
            );
        }
        label(
            &self.font,
            &format!("T+{:07} / 10 TPS", self.game.ticks),
            1253.,
            892.,
        );
    }
    fn modal(&mut self) -> bool {
        if self.overlay == Overlay::None {
            return false;
        }
        draw_rectangle(0., 0., W, H, Color::new(0., 0.015, 0.025, 0.86));
        let r = Rect::new(220., 110., 1000., 660.);
        draw_rectangle(r.x, r.y, r.w, r.h, PANEL);
        box_border(r, EDGE);
        draw_rectangle(r.x, r.y, 3., r.h, TEAL);
        if button(
            &self.font,
            "CLOSE [ESC]",
            Rect::new(1050., 130., 146., 30.),
            false,
        ) {
            self.overlay = Overlay::None;
            return false;
        }
        match self.overlay {
            Overlay::Contracts => self.commission_board(),
            Overlay::Blueprints => self.blueprint_panel(),
            Overlay::Catalog => self.catalog_panel(),
            Overlay::Menu => {
                label(&self.font, "UNIVERSE HELD / MENU OPEN", 250., 148.);
                text(&self.font, "A moment of stillness.", 250., 199., 30, INK);
                wrapped(
                    &self.font,
                    "Time does not pass while this menu is open. Closing the game also stops the universe.",
                    250.,
                    234.,
                    650.,
                    14,
                    MUTED,
                );
                label(&self.font, "SAVE SLOT", 250., 312.);
                for slot in 1..=3 {
                    if button(
                        &self.font,
                        &format!("SLOT {slot}"),
                        Rect::new(250. + (slot - 1) as f32 * 120., 330., 108., 36.),
                        self.slot == slot,
                    ) {
                        self.slot = slot;
                    }
                }
                if button(
                    &self.font,
                    "SAVE UNIVERSE [F5]",
                    Rect::new(250., 393., 360., 43.),
                    false,
                ) {
                    self.persist();
                }
                if button(
                    &self.font,
                    "LOAD SELECTED SLOT [F9]",
                    Rect::new(250., 450., 360., 43.),
                    false,
                ) {
                    self.load();
                }
                if button(
                    &self.font,
                    "NEW UNIVERSE",
                    Rect::new(250., 507., 360., 43.),
                    false,
                ) {
                    self.overlay = Overlay::New;
                    self.confirm_new = true;
                }
                if button(
                    &self.font,
                    "SAVE & QUIT",
                    Rect::new(250., 564., 360., 43.),
                    false,
                ) {
                    match save::save(&self.game, &save::slot_path(self.slot)) {
                        Ok(()) => return true,
                        Err(e) => self.message(format!("Save failed: {e}")),
                    }
                }
                label(
                    &self.font,
                    "LOCAL / OFFLINE / NO BACKGROUND SIMULATION",
                    250.,
                    710.,
                );
                wrapped(
                    &self.font,
                    "Autosave writes to the selected slot once per minute during active play. F5 saves immediately. A valid previous save is kept as a backup.",
                    672.,
                    333.,
                    470.,
                    14,
                    MUTED,
                );
                wrapped(
                    &self.font,
                    &format!("Save directory: {}", save::data_dir().display()),
                    672.,
                    454.,
                    470.,
                    12,
                    MUTED,
                );
            }
            Overlay::Research => {
                label(&self.font, "DISCOVERY / EPOCH 01", 250., 148.);
                text(&self.font, "Understand. Then connect.", 250., 201., 30, INK);
                let alloy: u32 = self
                    .game
                    .worlds
                    .iter()
                    .map(|w| w.produced.get(Resource::Alloy))
                    .sum();
                let circuits: u32 = self
                    .game
                    .worlds
                    .iter()
                    .map(|w| w.produced.get(Resource::Circuit))
                    .sum();
                for(i,(name,done,description,condition))in [("01 / ELECTRONICS",self.game.electronics,"Unlock Solar arrays and alternative smelting and Circuit recipes. Choose between fuel, power, space and mineral supply.",format!("Produce Alloy: {alloy}/5\nCost: 2 Alloy + 4 Conductors in cargo")),("02 / INTERCONNECTION",self.game.portals,"Unlock powered Portals. Send filtered resources between two independently ticking spaces.",format!("Produce Circuits: {circuits}/4\nRequires Electronics. No additional cost."))].into_iter().enumerate(){let x=250.+i as f32*474.;box_border(Rect::new(x,245.,450.,338.),EDGE);text(&self.font,name,x+22.,282.,18,if done{TEAL}else{INK});wrapped(&self.font,description,x+22.,322.,405.,14,MUTED);let mut y=436.;for row in condition.lines(){text(&self.font,row,x+22.,y,12,INK);y+=25.;}label(&self.font,if done{"DISCOVERED"}else{"ENGINEERING EXPERIMENT"},x+22.,555.);}
                if button(
                    &self.font,
                    "DISCOVER NEXT TECHNOLOGY",
                    Rect::new(250., 624., 450., 43.),
                    false,
                ) {
                    self.cmd(Command::Research);
                }
                wrapped(
                    &self.font,
                    "Only industrial output counts toward discovery. Handcrafting provides a way to recover from a construction mistake.",
                    728.,
                    634.,
                    450.,
                    13,
                    MUTED,
                );
            }
            Overlay::Cargo => {
                label(&self.font, "OBSERVER / CARGO & RECOVERY", 250., 148.);
                text(&self.font, "Carry only what matters.", 250., 200., 30, INK);
                label(
                    &self.font,
                    &format!("CAPACITY {} / 160 ITEMS", self.game.cargo.total()),
                    250.,
                    235.,
                );
                for (i, r) in RESOURCES.into_iter().enumerate() {
                    let y = 280. + i as f32 * 47.;
                    line(250., y + 17., 410.);
                    text(&self.font, r.symbol(), 255., y, 16, resource_color(r));
                    text(&self.font, r.name(), 315., y, 15, INK);
                    text(
                        &self.font,
                        &format!("{:03}", self.game.cargo.get(r)),
                        610.,
                        y,
                        16,
                        INK,
                    );
                }
                label(&self.font, "EMERGENCY HANDCRAFTING", 715., 282.);
                wrapped(
                    &self.font,
                    "Select a deposit and use Hand Extract to gather raw materials without power. Handcrafting is deliberately slower than industry.",
                    715.,
                    316.,
                    450.,
                    14,
                    MUTED,
                );
                text(
                    &self.font,
                    "2 Ferrite + 1 Carbon > 1 Alloy",
                    715.,
                    430.,
                    14,
                    AMBER,
                );
                if button(
                    &self.font,
                    "HANDCRAFT ALLOY",
                    Rect::new(715., 453., 450., 39.),
                    false,
                ) {
                    self.cmd(Command::Handcraft(Resource::Alloy));
                }
                text(
                    &self.font,
                    "1 Alloy + 1 Silicate > 2 Conductors",
                    715.,
                    534.,
                    14,
                    TEAL,
                );
                if button(
                    &self.font,
                    "HANDCRAFT CONDUCTORS",
                    Rect::new(715., 557., 450., 39.),
                    false,
                ) {
                    self.cmd(Command::Handcraft(Resource::Conductor));
                }
                wrapped(
                    &self.font,
                    "Machine inspector: load and collect up to 10 items at a time. Cargo is shared across spaces. Portals automate transport with power, capacity and transit time.",
                    250.,
                    661.,
                    895.,
                    13,
                    MUTED,
                );
            }
            Overlay::Guide => {
                label(&self.font, "FIELD GUIDE / THE FIRST SIGNAL", 250., 148.);
                text(
                    &self.font,
                    "Your absence makes it possible.",
                    250.,
                    201.,
                    29,
                    INK,
                );
                let sections = [
                    (
                        "01 / POWER",
                        "Build a Generator anywhere. Select it and load Carbon from cargo. One Carbon supplies 2,000 energy; each Generator provides 20 power to the world's starter grid.",
                    ),
                    (
                        "02 / MATERIAL FLOW",
                        "Place an Extractor on Ferrite. Face its output toward a Conveyor, then a Furnace and Storage. Adjacent structures connect automatically. Inputs accept from any side; output follows the white dot.",
                    ),
                    (
                        "03 / OBSERVATION",
                        "Switch spaces with Tab or the left cards. The space you leave starts ticking at 10 TPS. Release Observation shows passive telemetry while both worlds run. Nothing runs after you quit.",
                    ),
                    (
                        "04 / ELECTRONICS",
                        "Make 5 Alloy in Furnaces. Open Research and discover Electronics. Set an Assembler to Circuit fabrication. Load Conductors and Silicate. Make 4 Circuits, then discover Interconnection.",
                    ),
                    (
                        "05 / CONNECT TWO FACTORIES",
                        "Build a Portal and a powered Alloy line in each world. Select the sending Portal and Link. Feed its input directly or with a belt. Received items leave through the output arrow. Delivery waits while the receiving world is observed.",
                    ),
                    (
                        "06 / THE ENGINEERING GOAL",
                        "Deliver 20 items by Portal and produce 5 Alloy in each world. Try different layouts. World conditions vary by seed. Read the Commission Board to compare smelting, starlight and portal delay. You can keep building after the goal.",
                    ),
                ];
                for (i, (title, body)) in sections.iter().enumerate() {
                    let col = i % 2;
                    let row = i / 2;
                    let x = 250. + col as f32 * 474.;
                    let y = 249. + row as f32 * 137.;
                    text(&self.font, title, x, y, 13, TEAL);
                    wrapped(&self.font, body, x, y + 25., 444., 12, MUTED);
                }
                line(250., 659., 920.);
                wrapped(
                    &self.font,
                    "1-9 build | C commissions | R rotate | Q copy type | X demolish | Ctrl+Z undo new empty construction | F hand extract | E cargo | T research | G grid | WASD pan | Scroll zoom | Space pause | F5 save | F9 load | Escape menu",
                    250.,
                    691.,
                    920.,
                    12,
                    INK,
                );
            }
            Overlay::New => {
                label(&self.font, "CREATE / NEW UNIVERSE", 250., 148.);
                text(
                    &self.font,
                    "Begin again, somewhere else.",
                    250.,
                    205.,
                    27,
                    INK,
                );
                self.seed_entry(250., 280.);
                wrapped(
                    &self.font,
                    if self.confirm_new {
                        "Your current universe will be saved to the selected slot before the new one is created. Choose another slot in the menu to preserve separate universes."
                    } else {
                        "The seed determines geography, world conditions and commissions. All production follows deterministic rules."
                    },
                    250.,
                    420.,
                    870.,
                    14,
                    MUTED,
                );
                if button(
                    &self.font,
                    "CREATE UNIVERSE",
                    Rect::new(250., 545., 390., 46.),
                    true,
                ) {
                    if self.confirm_new {
                        match save::save(&self.game, &save::slot_path(self.slot)) {
                            Ok(()) => self.create(),
                            Err(e) => self.message(format!("Save failed: {e}")),
                        }
                    } else {
                        self.create();
                    }
                }
            }
            Overlay::None => {}
        }
        if get_time() < self.toast_until {
            wrapped(&self.font, &self.toast, 250., 744., 920., 12, TEAL);
        }
        false
    }
    fn commission_board(&mut self) {
        label(
            &self.font,
            &format!("COMMISSION BOARD / SURVEY {:02}", self.game.survey + 1),
            250.,
            148.,
        );
        text(
            &self.font,
            "Build for a universe beyond you.",
            250.,
            201.,
            27,
            INK,
        );
        for w in 0..2 {
            let x = 250. + w as f32 * 474.;
            let profile = &self.game.worlds[w].profile;
            text(
                &self.font,
                &format!("{} / {}", self.game.worlds[w].name, profile.name),
                x,
                242.,
                13,
                TEAL,
            );
            label(
                &self.font,
                &format!(
                    "Smelt {}x | Solar {} | Ore {}% | Transit {} ticks",
                    profile.smelting, profile.solar, profile.richness, profile.transit_ticks
                ),
                x,
                266.,
            );
        }
        let contracts = self.game.contracts.clone();
        for (index, contract) in contracts.iter().enumerate() {
            let x = 250. + index as f32 * 314.;
            let color = if contract.complete() { TEAL } else { INK };
            box_border(Rect::new(x, 295., 294., 331.), EDGE);
            label(
                &self.font,
                &format!("REQUEST {:02}", index + 1),
                x + 18.,
                325.,
            );
            text(&self.font, &contract.title, x + 18., 355., 17, color);
            text(
                &self.font,
                &format!("DESTINATION: {}", self.game.worlds[contract.world].name),
                x + 18.,
                389.,
                12,
                TEAL,
            );
            wrapped(
                &self.font,
                &format!(
                    "Consign {} {} from a Storage or Portal in this world. Goods are consumed by the commission.",
                    contract.amount,
                    contract.resource.name()
                ),
                x + 18.,
                423.,
                256.,
                12,
                MUTED,
            );
            text(
                &self.font,
                &format!(
                    "{} / {} {}",
                    contract.supplied,
                    contract.amount,
                    contract.resource.name()
                ),
                x + 18.,
                535.,
                13,
                color,
            );
            draw_rectangle(x + 18., 550., 258., 4., EDGE);
            draw_rectangle(
                x + 18.,
                550.,
                258. * contract.supplied as f32 / contract.amount as f32,
                4.,
                TEAL,
            );
            if button(
                &self.font,
                if contract.complete() {
                    "FULFILLED"
                } else {
                    "CONSIGN SELECTED STOCK"
                },
                Rect::new(x + 18., 579., 258., 31.),
                contract.complete(),
            ) {
                if let (Some(world), Some(pos)) = (self.game.observed, self.selected) {
                    self.cmd(Command::Consign {
                        world,
                        pos,
                        contract: index,
                    });
                } else {
                    self.message("Select a Storage or Portal in the destination world, then reopen Commissions");
                }
            }
        }
        if button(
            &self.font,
            "BEGIN NEXT SURVEY",
            Rect::new(250., 668., 294., 39.),
            false,
        ) {
            self.cmd(Command::NextSurvey);
        }
        wrapped(
            &self.font,
            if self.game.objective_complete() {
                "Select a buffer on the map, then press C to consign its stock. Fulfill all three requests to commission a new survey. There are no deadlines."
            } else {
                "Establish the First Signal to accept commissions: produce 5 Alloy in each world and deliver 20 items through Portals. You can plan for these requests now."
            },
            573.,
            665.,
            605.,
            12,
            MUTED,
        );
    }
    fn seed_entry(&mut self, x: f32, y: f32) {
        if button(
            &self.font,
            "NEW SEED",
            Rect::new(x + 410., y + 18., 145., 60.),
            false,
        ) {
            self.seed = macroquad::rand::gen_range(1u32, 1_000_000_000).to_string();
        }
        label(&self.font, "UNIVERSE SEED / TYPE A NUMBER", x, y);
        draw_rectangle(x, y + 18., 390., 60., BG);
        box_border(Rect::new(x, y + 18., 390., 60.), TEAL);
        text(
            &self.font,
            &format!(
                "{}{}",
                self.seed,
                if (get_time() * 2.) as i64 % 2 == 0 {
                    "_"
                } else {
                    " "
                }
            ),
            x + 20.,
            y + 58.,
            26,
            TEAL,
        );
        while let Some(c) = get_char_pressed() {
            if c.is_ascii_digit() && self.seed.len() < 12 {
                self.seed.push(c);
            }
        }
        if is_key_pressed(KeyCode::Backspace) {
            self.seed.pop();
        }
    }
    fn create(&mut self) {
        let seed = self.seed.parse().unwrap_or(7421);
        self.game = Game::new(seed);
        self.title = false;
        self.overlay = Overlay::None;
        self.confirm_new = false;
        self.selected = None;
        self.tool = None;
        self.camera = vec2(32., 33.);
        self.acc = 0.;
        self.autosave = get_time();
        self.message("Universe created. Open the Field Guide [F1] to begin.");
    }
    fn title_screen(&mut self) {
        clear_background(BG);
        for i in 0..40 {
            let y = i as f32 * 25.;
            draw_line(0., y, W, y, 0.5, Color::new(0.06, 0.10, 0.12, 1.));
        }
        let center = vec2(1060., 430.);
        for i in 0..7 {
            draw_circle_lines(
                center.x,
                center.y,
                76. + i as f32 * 43.,
                1.,
                if i == 2 { TEAL } else { EDGE },
            );
        }
        draw_ellipse_lines(center.x, center.y, 340., 83., -35., 1., TEAL);
        draw_line(650., 430., W, 430., 1., EDGE);
        draw_line(1060., 30., 1060., 830., 1., EDGE);
        for (x, y) in [(833., 324.), (1267., 569.), (1060., 228.), (993., 686.)] {
            draw_circle(x, y, 5., TEAL);
            draw_circle_lines(x, y, 10., 1., EDGE);
        }
        text(&self.font, "ABSENCE", 91., 179., 64, INK);
        text(
            &self.font,
            "T H E   U N O B S E R V E D",
            97.,
            219.,
            16,
            TEAL,
        );
        text(&self.font, "A universe moves", 97., 321., 32, INK);
        text(&self.font, "when you look away.", 97., 367., 32, INK);
        wrapped(
            &self.font,
            "An engineering sandbox about attention, time and the quiet machinery between worlds.",
            97.,
            416.,
            490.,
            15,
            MUTED,
        );
        self.seed_entry(97., 497.);
        if button(
            &self.font,
            "CREATE UNIVERSE  >",
            Rect::new(97., 603., 390., 48.),
            true,
        ) || is_key_pressed(KeyCode::Enter)
        {
            self.create();
        }
        for slot in 1..=3 {
            if button(
                &self.font,
                &format!("SLOT {slot}"),
                Rect::new(97. + (slot - 1) as f32 * 134., 675., 122., 31.),
                self.slot == slot,
            ) {
                self.slot = slot;
            }
        }
        if button(
            &self.font,
            "CONTINUE SELECTED SLOT",
            Rect::new(97., 721., 390., 38.),
            false,
        ) {
            self.load();
        }
        label(&self.font, "NATIVE LINUX / OFFLINE / EPOCH 01", 97., 835.);
        label(&self.font, "OBSERVATION ARRESTS LOCAL TIME.", 879., 823.);
        label(&self.font, "ABSENCE PERMITS CHANGE.", 879., 846.);
        if get_time() < self.toast_until {
            wrapped(&self.font, &self.toast, 97., 792., 680., 12, AMBER);
        }
    }
}
pub async fn run(quick: bool, capture: Option<String>) {
    CAPTURE_MODE.store(capture.is_some(), std::sync::atomic::Ordering::Relaxed);
    let font =
        load_ttf_font_from_bytes(include_bytes!("../assets/Mono.ttf")).expect("Bundled font");
    let mut a = App {
        design: DesignUi {
            file: absence::save::data_dir()
                .parent()
                .unwrap()
                .join("blueprints/module.json")
                .display()
                .to_string(),
            ..Default::default()
        },
        game: Game::new(7421),
        font,
        tool: None,
        dir: 0,
        selected: None,
        camera: vec2(32., 33.),
        zoom: 24.,
        overlay: Overlay::None,
        title: !quick,
        seed: "7421".into(),
        slot: 1,
        speed: 1,
        acc: 0.,
        last: get_time(),
        toast: String::new(),
        toast_until: 0.,
        demolish: false,
        grid: true,
        last_drag: None,
        autosave: get_time(),
        confirm_new: false,
        fullscreen: true,
    };
    let mut frame = 0;
    let mut last_pointer = mouse();
    let mut last_activity = get_time();
    let capture_target = capture.as_ref().map(|_| render_target(W as u32, H as u32));
    loop {
        frame += 1;
        let mut camera = Camera2D::from_display_rect(Rect::new(0., 0., W, H));
        if let Some(ref target) = capture_target {
            camera.render_target = Some(target.clone());
        } else {
            camera.zoom.y = -camera.zoom.y;
        }
        set_camera(&camera);
        let now = get_time();
        let elapsed = (now - a.last).min(0.25);
        a.last = now;
        if !a.title && a.overlay == Overlay::None && !a.game.paused && !a.game.step_mode {
            a.acc += elapsed * a.speed as f64;
            let mut budget = 0;
            while a.acc >= 0.1 && budget < 100 {
                a.game.tick();
                a.acc -= 0.1;
                budget += 1;
            }
        } else {
            a.acc = 0.;
        }
        if capture.is_none() {
            a.input();
        }
        if a.title {
            a.title_screen();
        } else {
            clear_background(BG);
            UI_BLOCKED.store(
                a.overlay != Overlay::None,
                std::sync::atomic::Ordering::Relaxed,
            );
            a.top();
            a.sidebar();
            a.map();
            a.toolbar();
            a.inspector();
            a.footer();
            UI_BLOCKED.store(false, std::sync::atomic::Ordering::Relaxed);
            if a.modal() {
                break;
            }
            if capture.is_none() && now - a.autosave > 60. && a.overlay == Overlay::None {
                a.persist();
                a.autosave = now;
            }
        }
        if let Some(ref target) = capture_target {
            set_default_camera();
            clear_background(BG);
            draw_texture_ex(
                &target.texture,
                0.,
                0.,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(screen_width(), screen_height())),
                    flip_y: true,
                    ..Default::default()
                },
            );
        }
        if let Some(ref directory) = capture {
            // Exercise the production renderer without desktop input or touching user saves.
            if frame % 20 == 0 {
                let stage = frame / 20;
                let names = [
                    "title",
                    "factory",
                    "generator",
                    "research",
                    "guide",
                    "cargo",
                    "menu",
                    "telemetry",
                    "portal",
                    "assembler",
                    "commissions",
                    "splitter-tool",
                    "solar",
                    "routing",
                ];
                if let Some(name) = names.get(stage - 1) {
                    std::fs::create_dir_all(directory).expect("Render output directory");
                    capture_target
                        .as_ref()
                        .unwrap()
                        .texture
                        .get_texture_data()
                        .export_png(&format!("{directory}/{stage:02}-{name}.png"));
                }
                match stage {
                    1 => {
                        a.create();
                        let start = 29 * SIZE + 26;
                        for (p, k) in [
                            (start, Kind::Extractor),
                            (start + 1, Kind::Conveyor),
                            (start + 2, Kind::Furnace),
                            (start + 3, Kind::Storage),
                            (start + SIZE, Kind::Generator),
                        ] {
                            a.cmd(Command::Build {
                                world: 0,
                                pos: p,
                                kind: k,
                                dir: 0,
                            });
                        }
                        a.cmd(Command::Load {
                            world: 0,
                            pos: start + SIZE,
                            resource: Resource::Carbon,
                        });
                        a.observe(Some(1));
                        a.game.advance(250);
                        a.observe(Some(0));
                        a.game.step_mode = true;
                    }
                    2 => a.selected = Some(30 * SIZE + 26),
                    3 => a.overlay = Overlay::Research,
                    4 => a.overlay = Overlay::Guide,
                    5 => a.overlay = Overlay::Cargo,
                    6 => a.overlay = Overlay::Menu,
                    7 => {
                        a.overlay = Overlay::None;
                        a.observe(None);
                    }
                    8 => {
                        a.game = crate::cli::scenario_game().expect("Engineering scenario");
                        a.observe(Some(0));
                        a.selected = Some(29 * SIZE + 30);
                    }
                    9 => a.selected = Some(32 * SIZE + 30),
                    10 => {
                        a.overlay = Overlay::Contracts;
                    }
                    11 => {
                        a.overlay = Overlay::None;
                        a.selected = None;
                        a.tool = Some(Kind::Splitter);
                    }
                    12 => {
                        a.tool = None;
                        a.observe(Some(1));
                        for _ in 0..3 {
                            a.cmd(Command::Collect {
                                world: 1,
                                pos: 34 * SIZE + 26,
                            });
                        }
                        a.observe(Some(0));
                        let silicate = a.game.worlds[0]
                            .deposits
                            .iter()
                            .position(|d| {
                                d.as_ref().is_some_and(|d| {
                                    d.resource == Resource::Silicate && d.amount > 6
                                })
                            })
                            .expect("Silicate deposit");
                        for _ in 0..2 {
                            a.cmd(Command::Harvest {
                                world: 0,
                                pos: silicate,
                            });
                            a.cmd(Command::Handcraft(Resource::Conductor));
                        }
                        a.cmd(Command::Build {
                            world: 0,
                            pos: 31 * SIZE + 32,
                            kind: Kind::Solar,
                            dir: 0,
                        });
                        a.cmd(Command::Build {
                            world: 0,
                            pos: 31 * SIZE + 31,
                            kind: Kind::Splitter,
                            dir: 0,
                        });
                        assert_eq!(
                            a.game.worlds[0].buildings[&(31 * SIZE + 32)].kind,
                            Kind::Solar
                        );
                        a.observe(Some(1));
                        a.game.advance(50);
                        a.observe(Some(0));
                        a.selected = Some(31 * SIZE + 32);
                    }
                    13 => a.selected = Some(31 * SIZE + 31),
                    _ => break,
                }
            }
        }
        if is_quit_requested() {
            if capture.is_some() {
                break;
            }
            if !a.title {
                match save::save(&a.game, &save::slot_path(a.slot)) {
                    Ok(()) => break,
                    Err(e) => {
                        prevent_quit();
                        a.overlay = Overlay::Menu;
                        a.message(format!("Save failed: {e}"));
                    }
                }
            } else {
                break;
            }
        }
        let pointer = mouse();
        if pointer.distance_squared(last_pointer) > 0.1
            || !get_keys_down().is_empty()
            || is_mouse_button_down(MouseButton::Left)
        {
            last_activity = get_time();
        }
        last_pointer = pointer;
        if capture.is_none() && get_time() - last_activity > 2. {
            std::thread::sleep(std::time::Duration::from_millis(75));
        }
        next_frame().await;
    }
}
static UI_BLOCKED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

static CAPTURE_MODE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
