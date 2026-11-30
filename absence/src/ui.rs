mod commissions;
mod display;
mod engineering;
mod guide;
mod laboratory;
mod metrics;
mod preferences;
pub(crate) mod theme;
mod tutorial;
mod universe;
use absence::localization as loc;
use absence::{save, sim::*};
use display::{
    draw_circle_lines, draw_ellipse_lines, draw_line, draw_rectangle, draw_rectangle_lines,
};
use engineering::DesignUi;
use macroquad::prelude::*;
use theme::{accent, amber, bg, edge, ink, muted, panel};
const W: f32 = 1440.;
const H: f32 = 900.;
const MAP: Rect = Rect::new(248., 114., 900., 628.);
#[derive(Clone, Copy, Debug, PartialEq)]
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
    Configure,
    Statistics,
    Events,
    Power,
    Lab,
    Settings,
}
struct App {
    design: DesignUi,
    ui_pan: Vec2,
    ui_drag: Option<Vec2>,
    preferences: preferences::Preferences,
    last_event: String,
    ephemeral: bool,
    campaign: Option<Game>,
    tutorial: Option<absence::tutorial::Tutorial>,
    practice_view: Option<tutorial::PracticeView>,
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
    if CAPTURE_MODE.load(std::sync::atomic::Ordering::Relaxed) {
        return vec2(840., 410.);
    }
    let (x, y) = mouse_position();
    let p = display::viewport().from_pixel([x * screen_dpi_scale(), y * screen_dpi_scale()]);
    vec2(p[0], p[1])
}
fn text(font: &Font, s: &str, x: f32, y: f32, size: u16, color: Color) {
    let translated = loc::tr(s);
    text_raw(font, &translated, x, y, size, color);
}
fn text_raw(font: &Font, s: &str, x: f32, y: f32, size: u16, color: Color) {
    let view = display::viewport();
    let anchor = view.snap([x, y]);
    let (font_size, font_scale) = view.font(size);
    draw_text_ex(
        s,
        anchor[0],
        anchor[1],
        TextParams {
            font: Some(font),
            font_size,
            font_scale,
            color,
            ..Default::default()
        },
    );
}
fn line(x: f32, y: f32, w: f32) {
    draw_line(x, y, x + w, y, 1., edge());
}
fn box_border(r: Rect, color: Color) {
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 1., color);
}
// Measure the nominal size once, then rasterize the chosen size. Walking every
// intermediate size needlessly populates the glyph atlas, especially in Cyrillic.
fn fitted_size(font: &Font, s: &str, width: f32, min: u16, max: u16) -> u16 {
    let measured = display::measured(font, s, max).width;
    if measured <= width {
        return max;
    }
    let mut size = (max as f32 * width / measured)
        .floor()
        .clamp(min as f32, max as f32) as u16;
    while size > min && display::measured(font, s, size).width > width {
        size -= 1;
    }
    size
}
fn label(font: &Font, s: &str, x: f32, y: f32) {
    let translated = loc::tr(s);
    let width = if x <= 40. {
        230. - x
    } else if x >= 1148. {
        W - x - 18.
    } else if y == 148. {
        1040. - x
    } else {
        W - x - 18.
    };
    let size = fitted_size(font, &translated, width, 8, 11);
    text_raw(font, &translated, x, y, size, muted());
}
fn wrapped(font: &Font, s: &str, x: f32, mut y: f32, width: f32, size: u16, color: Color) -> f32 {
    let translated = loc::tr(s);
    let mut row = String::new();
    for word in translated.split_whitespace() {
        let candidate = if row.is_empty() {
            word.into()
        } else {
            format!("{row} {word}")
        };
        if display::measured(font, &candidate, size).width > width && !row.is_empty() {
            text_raw(font, &row, x, y, size, color);
            y += size as f32 + 7.;
            row = word.into();
        } else {
            row = candidate;
        }
    }
    if !row.is_empty() {
        text_raw(font, &row, x, y, size, color);
        y += size as f32 + 7.;
    }
    y
}
fn button(font: &Font, s: &str, r: Rect, active: bool) -> bool {
    display::record_control(s, r, UI_BLOCKED.load(std::sync::atomic::Ordering::Relaxed));
    let translated = loc::tr(s);
    let s = translated.as_ref();
    let hover = r.contains(mouse());
    draw_rectangle(
        r.x,
        r.y,
        r.w,
        r.h,
        if active {
            theme::wash(accent(), 0.17)
        } else if hover {
            theme::wash(ink(), 0.10)
        } else {
            panel()
        },
    );
    box_border(
        r,
        if active {
            accent()
        } else if hover {
            muted()
        } else {
            edge()
        },
    );
    let size = fitted_size(font, s, r.w - 10., 9, 12);
    text(
        font,
        s,
        r.x + (r.w - display::measured(font, s, size).width) / 2.,
        r.y + r.h / 2. + 4.,
        size,
        if active { accent() } else { ink() },
    );
    hover
        && !CAPTURE_MODE.load(std::sync::atomic::Ordering::Relaxed)
        && !UI_BLOCKED.load(std::sync::atomic::Ordering::Relaxed)
        && is_mouse_button_pressed(MouseButton::Left)
}
fn resource_color(r: Resource) -> Color {
    if theme::current() == theme::Theme::Blueprint {
        return match r {
            Resource::Ferrite => Color::from_rgba(156, 77, 45, 255),
            Resource::Silicate => Color::from_rgba(35, 114, 136, 255),
            Resource::Carbon => Color::from_rgba(92, 93, 108, 255),
            Resource::Alloy => amber(),
            Resource::Conductor => accent(),
            Resource::Circuit | Resource::Crystal => Color::from_rgba(125, 71, 142, 255),
        };
    }
    match r {
        Resource::Ferrite => Color::new(0.79, 0.48, 0.32, 1.),
        Resource::Silicate => Color::new(0.47, 0.73, 0.78, 1.),
        Resource::Carbon => Color::new(0.58, 0.59, 0.64, 1.),
        Resource::Alloy => amber(),
        Resource::Conductor => accent(),
        Resource::Circuit => Color::new(0.72, 0.62, 0.97, 1.),
        Resource::Crystal => Color::new(0.72, 0.49, 0.76, 1.),
    }
}
fn stock_text(stock: &Inventory) -> String {
    RESOURCES
        .into_iter()
        .filter(|&r| stock.get(r) > 0)
        .map(|r| format!("{} {}", stock.get(r), loc::tr(r.name())))
        .collect::<Vec<_>>()
        .join(", ")
}
fn icon(k: Kind, c: Vec2, s: f32, color: Color, dir: u8) {
    configured_icon(k, c, s, color, dir, false);
}
fn configured_icon(k: Kind, c: Vec2, s: f32, color: Color, dir: u8, mirrored: bool) {
    if theme::machine(k, c, s, color, dir, mirrored) {
        return;
    }
    let q = s * 0.36;
    match k {
        Kind::LabSource | Kind::LabSink => {
            draw_circle_lines(c.x, c.y, q, 1.5, color);
            draw_line(c.x - q * 0.5, c.y, c.x + q * 0.5, c.y, 1.6, color);
            if k == Kind::LabSource {
                draw_line(c.x, c.y - q * 0.5, c.x, c.y + q * 0.5, 1.6, color);
            }
        }
        Kind::PowerPole => {
            draw_line(c.x, c.y - q, c.x, c.y + q, 1.6, color);
            draw_line(c.x - q, c.y - q * 0.4, c.x + q, c.y - q * 0.4, 1.6, color);
            draw_circle(c.x, c.y - q, 2., color);
        }
        Kind::Battery => {
            draw_rectangle_lines(c.x - q * 0.7, c.y - q, q * 1.4, q * 2., 1.6, color);
            draw_line(
                c.x - q * 0.3,
                c.y - q * 0.3,
                c.x + q * 0.3,
                c.y - q * 0.3,
                1.5,
                color,
            );
            draw_line(c.x, c.y - q * 0.6, c.x, c.y, 1.5, color);
            draw_line(
                c.x - q * 0.3,
                c.y + q * 0.5,
                c.x + q * 0.3,
                c.y + q * 0.5,
                1.5,
                color,
            );
        }
        Kind::PowerSwitch => {
            draw_circle_lines(c.x - q, c.y, 2., 1.3, color);
            draw_circle_lines(c.x + q, c.y, 2., 1.3, color);
            draw_line(c.x - q, c.y, c.x + q * 0.7, c.y - q, 1.6, color);
        }
        Kind::UndergroundIn | Kind::UndergroundOut => {
            draw_rectangle_lines(c.x - q, c.y - q, q * 2., q * 2., 1.5, color);
            let angle = dir as f32 * std::f32::consts::FRAC_PI_2;
            let v = vec2(angle.cos(), angle.sin());
            draw_line(
                c.x - v.x * q * 0.6,
                c.y - v.y * q * 0.6,
                c.x + v.x * q * 0.6,
                c.y + v.y * q * 0.6,
                1.8,
                color,
            );
            let offset = if k == Kind::UndergroundIn { -1. } else { 1. };
            draw_circle(
                c.x + v.x * q * 0.6 * offset,
                c.y + v.y * q * 0.6 * offset,
                2.,
                color,
            );
        }
        Kind::Solar => {
            draw_rectangle_lines(c.x - q, c.y - q * 0.55, q * 2., q * 1.3, 1.5, color);
            draw_line(c.x, c.y - q * 0.55, c.x, c.y + q * 0.75, 1., color);
            draw_line(c.x - q, c.y + q * 0.1, c.x + q, c.y + q * 0.1, 1., color);
            draw_circle(c.x + q * 0.65, c.y - q * 0.9, q * 0.22, color);
        }
        Kind::Splitter => {
            let rotate = |mut p: Vec2| {
                if mirrored {
                    p.y = -p.y;
                }
                match dir % 4 {
                    0 => p,
                    1 => vec2(-p.y, p.x),
                    2 => -p,
                    _ => vec2(p.y, -p.x),
                }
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
        let tracked = self.tutorial.as_ref().map(|_| c.clone());
        let result = self.game.command(c);
        if let (Some(tutorial), Some(command)) = (&mut self.tutorial, tracked) {
            tutorial.record(&command, result.is_ok());
        }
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
        if self.tutorial.is_some() {
            self.message("Practice is temporary. Leave the tutorial to return to your campaign.");
            return;
        }
        if self.ephemeral {
            self.message("Demonstration fixture is temporary. Export Blueprints or create a New Universe for a campaign.");
            return;
        }
        if self.game.lab && self.design.lab_from_title {
            self.message(
                "Laboratory state is temporary. Export a Blueprint to preserve a construction.",
            );
            return;
        }
        let game = self.campaign.as_ref().unwrap_or(&self.game);
        match save::save(game, &save::slot_path(self.slot)) {
            Ok(()) => self.message(format!("Universe saved to slot {}", self.slot)),
            Err(e) => self.message(format!("Save failed: {e}")),
        }
    }
    fn load(&mut self) {
        if self.tutorial.is_some() {
            self.leave_tutorial();
        }
        if self.game.lab {
            self.leave_lab();
        }
        match save::load(&save::slot_path(self.slot)) {
            Ok((g, backup)) => {
                self.ephemeral = false;
                self.game = g;
                self.title = false;
                self.overlay = Overlay::None;
                self.tool = None;
                self.selected = None;
                self.design.preview = None;
                self.design.selection = None;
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
        if self.tutorial.is_some() && m.y >= 560. && m.y < MAP.bottom() {
            return None;
        }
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
        let control = is_key_down(KeyCode::LeftControl)
            || is_key_down(KeyCode::RightControl)
            || is_key_pressed(KeyCode::LeftControl)
            || is_key_pressed(KeyCode::RightControl);
        if control && is_key_pressed(KeyCode::Key0) {
            self.ui_pan = vec2(0.5, 0.5);
            self.set_ui_scale(100);
        }
        if control && is_key_pressed(KeyCode::Minus) {
            self.set_ui_scale(self.preferences.ui_scale.saturating_sub(25));
        }
        if control && is_key_pressed(KeyCode::Equal) {
            self.set_ui_scale(self.preferences.ui_scale + 25);
        }
        if is_key_pressed(KeyCode::F11) {
            self.fullscreen = !self.fullscreen;
            set_fullscreen(self.fullscreen);
        }
        if self.title && self.overlay == Overlay::None && is_key_pressed(KeyCode::Escape) {
            macroquad::miniquad::window::request_quit();
            return;
        }

        if is_key_pressed(KeyCode::Escape) && self.design.lab_remaining > 0 {
            self.stop_lab_run();
            return;
        }
        if is_key_pressed(KeyCode::Escape) {
            if self.overlay != Overlay::None {
                self.overlay = Overlay::None;
            } else if self.design.preview.is_some() {
                self.design.preview = None;
            } else if self.tool.is_some() || self.demolish {
                self.tool = None;
                self.demolish = false;
            } else {
                self.overlay = Overlay::Menu;
            }
            self.acc = 0.;
        }
        if is_key_pressed(KeyCode::F1) {
            if self.design.lab_remaining > 0 {
                self.stop_lab_run();
            }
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
            let next = self
                .game
                .observed
                .and_then(|current| {
                    ((current + 1)..self.game.worlds.len()).find(|&i| self.game.worlds[i].unlocked)
                })
                .or_else(|| {
                    if self.game.observed.is_none() {
                        Some(0)
                    } else {
                        None
                    }
                });
            self.observe(next);
        }
        if is_key_pressed(KeyCode::U) {
            self.observe(None);
        }
        if is_key_pressed(KeyCode::P) {
            self.overlay = Overlay::Statistics;
        }
        if is_key_pressed(KeyCode::F4) {
            self.overlay = Overlay::Events;
        }

        if is_key_pressed(KeyCode::T) {
            self.overlay = Overlay::Research;
        }
        let control = is_key_down(KeyCode::LeftControl)
            || is_key_down(KeyCode::RightControl)
            || is_key_pressed(KeyCode::LeftControl)
            || is_key_pressed(KeyCode::RightControl);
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
        if is_key_pressed(KeyCode::F6) {
            self.overlay = Overlay::Lab;
        }
        if is_key_pressed(KeyCode::N) {
            self.overlay = Overlay::Power;
        }
        if is_key_pressed(KeyCode::K) {
            self.design.layer = if self.design.layer == 2 { 0 } else { 2 };
        }
        if is_key_pressed(KeyCode::J)
            && let Some(w) = self.game.observed
        {
            self.jump_to_problem(w);
        }
        if is_key_pressed(KeyCode::L) {
            self.design.layer = if self.design.layer == 1 { 0 } else { 1 };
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
            && (is_key_down(KeyCode::LeftControl)
                || is_key_down(KeyCode::RightControl)
                || is_key_pressed(KeyCode::LeftControl)
                || is_key_pressed(KeyCode::RightControl))
        {
            self.cmd(Command::Undo);
        }
        if control {
            for (i, key) in [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4]
                .into_iter()
                .enumerate()
            {
                if is_key_pressed(key) {
                    self.observe(Some(i));
                }
            }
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
            if is_key_pressed(key) && !control {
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
        if display::navigation_hit() {
            return;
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
        draw_rectangle(0., 0., W, 72., panel());
        draw_rectangle(20., 21., 27., 27., theme::wash(accent(), 0.18));
        draw_circle_lines(33.5, 34.5, 8., 1.6, accent());
        draw_line(29., 34.5, 38., 34.5, 1., accent());
        theme::title_art(&self.font);
        text(&self.font, "ABSENCE", 59., 35., 22, ink());
        label(&self.font, "THE UNOBSERVED", 60., 53.);
        label(
            &self.font,
            &format!("UNIVERSE {:05}", self.game.seed),
            270.,
            30.,
        );
        text(
            &self.font,
            if self.game.lab {
                "ENGINEERING LAB / ISOLATED"
            } else if self.tutorial.is_some() {
                "PRACTICE / ISOLATED UNIVERSE"
            } else if self.ephemeral {
                "DEMONSTRATION / TEMPORARY"
            } else if self.game.portals {
                "EPOCH 01 / INTERCONNECTION"
            } else {
                "EPOCH 01 / AWAKENING"
            },
            270.,
            50.,
            12,
            accent(),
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
        self.sidebar_engineering();
    }
    fn map(&mut self) {
        draw_rectangle(MAP.x, 72., MAP.w, 42., panel());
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
        if button(
            &self.font,
            "POWER [K]",
            Rect::new(677., 80., 120., 25.),
            self.design.layer == 2,
        ) {
            self.design.layer = if self.design.layer == 2 { 0 } else { 2 };
        }
        if button(
            &self.font,
            "FLOW [L]",
            Rect::new(815., 80., 120., 25.),
            self.design.layer == 1,
        ) {
            self.design.layer = if self.design.layer == 1 { 0 } else { 1 };
        }
        text(&self.font, "II LOCAL TIME HELD", 961., 98., 11, accent());
        draw_rectangle(MAP.x, MAP.y, MAP.w, MAP.h, bg());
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
                theme::terrain(
                    w,
                    p,
                    world.terrain[p],
                    Rect::new(sx, sy, self.zoom, self.zoom),
                    self.grid,
                );
                if let Some(d) = &world.deposits[p]
                    && d.amount > 0
                {
                    let col = resource_color(d.resource);
                    draw_rectangle(
                        sx + 1.,
                        sy + 1.,
                        self.zoom - 2.,
                        self.zoom - 2.,
                        theme::wash(col, 0.14),
                    );
                    if theme::ore(Rect::new(sx, sy, self.zoom, self.zoom), col, d.resource, p) {
                        // Pixel mineral clusters replace the vector deposit mark.
                    } else if self.zoom >= 20. {
                        draw_poly_lines(
                            sx + self.zoom / 2.,
                            sy + self.zoom / 2.,
                            4,
                            self.zoom * 0.29,
                            0.,
                            1.,
                            theme::wash(col, 0.7),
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
                    draw_rectangle(sx + 1., sy + 1., self.zoom - 2., self.zoom - 2., panel());
                    let col = match b.kind {
                        Kind::Furnace => amber(),
                        Kind::Portal => Color::new(0.72, 0.62, 0.97, 1.),
                        _ => accent(),
                    };
                    draw_rectangle_lines(
                        sx + 1.,
                        sy + 1.,
                        self.zoom - 2.,
                        self.zoom - 2.,
                        1.,
                        theme::wash(col, 0.55),
                    );
                    configured_icon(
                        b.kind,
                        vec2(sx + self.zoom / 2., sy + self.zoom / 2.),
                        self.zoom * 0.82,
                        col,
                        b.dir,
                        b.mirrored,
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
                        draw_circle(c.x, c.y, 1.6, ink());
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
                    draw_rectangle_lines(
                        sx - 1.,
                        sy - 1.,
                        self.zoom + 2.,
                        self.zoom + 2.,
                        2.,
                        ink(),
                    );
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
                    if self.demolish { amber() } else { accent() },
                );
                if let Some(k) = self.tool {
                    icon(
                        k,
                        v + Vec2::splat(self.zoom / 2.),
                        self.zoom * 0.8,
                        accent(),
                        self.dir,
                    );
                }
            }
        }
        if self.design.preview.is_none() && self.tutorial.is_none() {
            draw_rectangle(268., MAP.bottom() - 63., 427., 44., panel());
            draw_rectangle(268., MAP.bottom() - 63., 2., 44., accent());
            text(
                &self.font,
                "TIME IS STILL HERE.",
                282.,
                MAP.bottom() - 44.,
                12,
                accent(),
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
    }
    fn network(&mut self) {
        self.universe_panel();
    }
    fn inspector(&mut self) {
        draw_rectangle(1148., 72., 292., 804., panel());
        draw_line(1148., 72., 1148., 876., 1., edge());
        label(&self.font, "INSPECTOR", 1170., 101.);
        if self.tutorial.is_some() && self.selected.is_none() {
            self.practice_inspector();
            return;
        }
        if let (Some(w), Some(p)) = (self.game.observed, self.selected) {
            text(
                &self.font,
                &format!("TILE {:02} : {:02}", p % SIZE, p / SIZE),
                1170.,
                132.,
                16,
                ink(),
            );
            line(1170., 150., 248.);
            if let Some(b) = self.game.worlds[w].buildings.get(&p).cloned() {
                configured_icon(b.kind, vec2(1191., 185.), 35., accent(), b.dir, b.mirrored);
                text(&self.font, b.kind.name(), 1220., 182., 17, ink());
                text(
                    &self.font,
                    "II Observation freeze",
                    1170.,
                    222.,
                    12,
                    accent(),
                );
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
                    muted(),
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
                    if button(
                        &self.font,
                        &format!("RECIPE: {}", recipe.name),
                        Rect::new(1170., yy, 248., 30.),
                        true,
                    ) {
                        self.overlay = Overlay::Configure;
                    }
                    yy += 38.;
                }
                label(&self.font, "LOAD FROM CARGO / UP TO 10", 1170., yy + 8.);
                yy += 21.;
                for r in RESOURCES {
                    if b.accepts(r, &self.game.recipes) && self.game.cargo.get(r) > 0 {
                        if button(
                            &self.font,
                            &if b.kind == Kind::Generator {
                                format!("LOAD CARBON ({})", self.game.cargo.get(r))
                            } else {
                                format!("+ {} ({})", r.name(), self.game.cargo.get(r))
                            },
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
                    "CONFIGURE / PRIORITIES",
                    Rect::new(1170., 707., 248., 29.),
                    false,
                ) {
                    self.overlay = Overlay::Configure;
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
                    ink(),
                );
                wrapped(
                    &self.font,
                    "Build an Extractor here, or collect a small batch by hand. Automated extraction requires power.",
                    1170.,
                    253.,
                    248.,
                    13,
                    muted(),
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
                    muted(),
                );
            }
            return;
        }
        text(&self.font, "THE FIRST SIGNAL", 1170., 138., 17, ink());
        wrapped(
            &self.font,
            "Create a self-sustaining connection between two silent worlds.",
            1170.,
            169.,
            245.,
            13,
            muted(),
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
                if *done { accent() } else { muted() },
            );
            text(
                &self.font,
                title,
                1200.,
                y,
                12,
                if *done { accent() } else { ink() },
            );
            wrapped(&self.font, sub, 1200., y + 22., 214., 11, muted());
        }
        if self.game.objective_complete() {
            text(&self.font, "SIGNAL ESTABLISHED.", 1170., 788., 16, accent());
            wrapped(
                &self.font,
                "Commission board open [C].",
                1170.,
                812.,
                240.,
                12,
                muted(),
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
        draw_rectangle(248., 742., 900., 134., panel());
        line(248., 742., 900.);
        if button(
            &self.font,
            "BUILD [F2]",
            Rect::new(268., 750., 120., 25.),
            false,
        ) {
            self.overlay = Overlay::Catalog;
            self.design.search.clear();
        }
        if button(
            &self.font,
            "BLUEPRINTS [B]",
            Rect::new(398., 750., 150., 25.),
            false,
        ) {
            self.overlay = Overlay::Blueprints;
        }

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
        for (i, k) in KINDS.into_iter().take(9).enumerate() {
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
                if active { accent() } else { ink() },
                self.dir,
            );
            let name = loc::tr(k.name());
            let size = fitted_size(&self.font, &name, 79., 8, 12);
            text_raw(
                &self.font,
                &name,
                x + 8.,
                835.,
                size,
                if active { accent() } else { ink() },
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
        draw_rectangle(0., 876., W, 24., panel());
        line(0., 876., W);
        label(
            &self.font,
            &if self.game.lab {
                "LAB RESOURCES".into()
            } else {
                format!("CARGO {:03}/160", self.game.cargo.total())
            },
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
                &loc::tr(&self.toast).chars().take(103).collect::<String>(),
                532.,
                892.,
                11,
                if self.toast.starts_with('!') {
                    amber()
                } else {
                    accent()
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
        draw_rectangle(r.x, r.y, r.w, r.h, panel());
        box_border(r, edge());
        draw_rectangle(r.x, r.y, 3., r.h, accent());
        if button(
            &self.font,
            "CLOSE [ESC]",
            Rect::new(1050., 130., 146., 30.),
            false,
        ) {
            if self.design.lab_remaining > 0 {
                self.stop_lab_run();
            } else {
                self.overlay = Overlay::None;
            }
            return false;
        }
        match self.overlay {
            Overlay::Contracts => self.commission_board(),
            Overlay::Blueprints => self.blueprint_panel(),
            Overlay::Catalog => self.catalog_panel(),
            Overlay::Configure => self.configuration_panel(),
            Overlay::Statistics => self.statistics_panel(),
            Overlay::Events => self.events_panel(),
            Overlay::Power => self.power_panel(),
            Overlay::Lab => self.lab_panel(),
            Overlay::Menu => {
                label(&self.font, "UNIVERSE HELD / MENU OPEN", 250., 148.);
                text(&self.font, "A moment of stillness.", 250., 199., 30, ink());
                wrapped(
                    &self.font,
                    "Time does not pass while this menu is open. Closing the game also stops the universe.",
                    250.,
                    234.,
                    650.,
                    14,
                    muted(),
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
                    if self.tutorial.is_some() {
                        self.leave_tutorial();
                    }
                    if self.game.lab {
                        self.leave_lab();
                    }
                    self.overlay = Overlay::New;
                    self.confirm_new = true;
                }
                if button(
                    &self.font,
                    if self.tutorial.is_some() {
                        "LEAVE TUTORIAL"
                    } else {
                        "SAVE & QUIT"
                    },
                    Rect::new(250., 564., 360., 43.),
                    false,
                ) {
                    if self.tutorial.is_some() {
                        self.leave_tutorial();
                        return false;
                    }
                    if self.game.lab && self.design.lab_from_title {
                        self.leave_lab();
                        return true;
                    }
                    if self.game.lab {
                        self.leave_lab();
                    }
                    if self.ephemeral {
                        return true;
                    }
                    match save::save(&self.game, &save::slot_path(self.slot)) {
                        Ok(()) => return true,
                        Err(e) => self.message(format!("Save failed: {e}")),
                    }
                }
                if button(
                    &self.font,
                    "ENGINEERING LAB [F6]",
                    Rect::new(672., 565., 450., 40.),
                    false,
                ) {
                    self.overlay = Overlay::Lab;
                }
                if button(
                    &self.font,
                    "POWER NETWORKS [N]",
                    Rect::new(672., 620., 450., 40.),
                    false,
                ) {
                    self.overlay = Overlay::Power;
                }
                if button(
                    &self.font,
                    "SETTINGS / LANGUAGE & GRAPHICS",
                    Rect::new(250., 625., 360., 38.),
                    false,
                ) {
                    self.overlay = Overlay::Settings;
                }
                if button(
                    &self.font,
                    if self.tutorial.is_some() {
                        "LEAVE TUTORIAL"
                    } else {
                        "LEARN TO PLAY"
                    },
                    Rect::new(672., 675., 450., 38.),
                    false,
                ) {
                    if self.tutorial.is_some() {
                        self.leave_tutorial();
                    } else {
                        self.enter_tutorial();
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
                    muted(),
                );
                wrapped(
                    &self.font,
                    &format!("Save directory: {}", save::data_dir().display()),
                    672.,
                    454.,
                    470.,
                    12,
                    muted(),
                );
            }
            Overlay::Research => self.research_panel(),
            Overlay::Cargo => {
                label(&self.font, "OBSERVER / CARGO & RECOVERY", 250., 148.);
                text(
                    &self.font,
                    "Carry only what matters.",
                    250.,
                    200.,
                    30,
                    ink(),
                );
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
                    text(&self.font, r.name(), 315., y, 15, ink());
                    text(
                        &self.font,
                        &format!("{:03}", self.game.cargo.get(r)),
                        610.,
                        y,
                        16,
                        ink(),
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
                    muted(),
                );
                text(
                    &self.font,
                    "2 Ferrite + 1 Carbon > 1 Alloy",
                    715.,
                    430.,
                    14,
                    amber(),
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
                    accent(),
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
                    muted(),
                );
            }
            Overlay::Guide => self.guide_panel(),
            Overlay::Settings => self.settings_panel(),
            Overlay::New => {
                label(&self.font, "CREATE / NEW UNIVERSE", 250., 148.);
                text(
                    &self.font,
                    "Begin again, somewhere else.",
                    250.,
                    205.,
                    27,
                    ink(),
                );
                self.seed_entry(250., 280.);
                wrapped(
                    &self.font,
                    if self.confirm_new && !self.ephemeral {
                        "Your current universe will be saved to the selected slot before the new one is created. Choose another slot in the menu to preserve separate universes."
                    } else {
                        "The seed determines geography, world conditions and commissions. All production follows deterministic rules."
                    },
                    250.,
                    420.,
                    870.,
                    14,
                    muted(),
                );
                if button(
                    &self.font,
                    "CREATE UNIVERSE",
                    Rect::new(250., 545., 390., 46.),
                    true,
                ) {
                    if self.confirm_new && !self.ephemeral {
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
            wrapped(&self.font, &self.toast, 250., 744., 920., 12, accent());
        }
        false
    }
    fn commission_board(&mut self) {
        self.commission_board_v3();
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
        draw_rectangle(x, y + 18., 390., 60., bg());
        box_border(Rect::new(x, y + 18., 390., 60.), accent());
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
            accent(),
        );
        if CAPTURE_MODE.load(std::sync::atomic::Ordering::Relaxed)
            || (self.title && self.overlay != Overlay::None)
            || is_key_down(KeyCode::LeftControl)
            || is_key_down(KeyCode::RightControl)
            || is_key_pressed(KeyCode::LeftControl)
            || is_key_pressed(KeyCode::RightControl)
        {
            return;
        }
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
        if self.tutorial.is_some() {
            self.leave_tutorial();
        }
        if self.game.lab {
            self.leave_lab();
        }
        let seed = self.seed.parse().unwrap_or(7421);
        self.ephemeral = false;
        self.game = Game::new(seed);
        self.title = false;
        self.overlay = Overlay::None;
        self.confirm_new = false;
        self.design.preview = None;
        self.design.selection = None;
        self.selected = None;
        self.tool = None;
        self.camera = vec2(32., 33.);
        self.acc = 0.;
        self.autosave = get_time();
        self.message("Universe created. Open the Field Guide [F1] to begin.");
    }
    fn title_screen(&mut self) {
        clear_background(bg());
        for i in 0..40 {
            let y = i as f32 * 25.;
            draw_line(0., y, W, y, 0.5, theme::wash(edge(), 0.55));
        }
        let center = vec2(1060., 430.);
        for i in 0..7 {
            draw_circle_lines(
                center.x,
                center.y,
                76. + i as f32 * 43.,
                1.,
                if i == 2 { accent() } else { edge() },
            );
        }
        draw_ellipse_lines(center.x, center.y, 340., 83., -35., 1., accent());
        draw_line(650., 430., W, 430., 1., edge());
        draw_line(1060., 30., 1060., 830., 1., edge());
        for (x, y) in [(833., 324.), (1267., 569.), (1060., 228.), (993., 686.)] {
            draw_circle(x, y, 5., accent());
            draw_circle_lines(x, y, 10., 1., edge());
        }
        theme::title_art(&self.font);
        text(&self.font, "ABSENCE", 91., 179., 64, ink());
        text(
            &self.font,
            "T H E   U N O B S E R V E D",
            97.,
            219.,
            16,
            accent(),
        );
        text(&self.font, "A universe moves", 97., 321., 32, ink());
        text(&self.font, "when you look away.", 97., 367., 32, ink());
        wrapped(
            &self.font,
            "An engineering sandbox about attention, time and the quiet machinery between worlds.",
            97.,
            416.,
            490.,
            15,
            muted(),
        );
        self.seed_entry(97., 497.);
        UI_BLOCKED.store(
            self.overlay != Overlay::None || display::navigation_hit(),
            std::sync::atomic::Ordering::Relaxed,
        );
        if button(
            &self.font,
            "LEARN TO PLAY",
            Rect::new(97., 592., 265., 42.),
            false,
        ) {
            self.enter_tutorial();
        }
        if button(
            &self.font,
            "SETTINGS",
            Rect::new(377., 592., 275., 42.),
            false,
        ) {
            self.overlay = Overlay::Settings;
        }
        if button(
            &self.font,
            "ENGINEERING LAB",
            Rect::new(507., 650., 145., 48.),
            false,
        ) {
            self.enter_lab();
        }
        if button(
            &self.font,
            "CREATE UNIVERSE  >",
            Rect::new(97., 650., 390., 48.),
            true,
        ) || (!CAPTURE_MODE.load(std::sync::atomic::Ordering::Relaxed)
            && self.overlay == Overlay::None
            && is_key_pressed(KeyCode::Enter))
        {
            self.create();
        }
        for slot in 1..=3 {
            if button(
                &self.font,
                &format!("SLOT {slot}"),
                Rect::new(97. + (slot - 1) as f32 * 134., 716., 122., 31.),
                self.slot == slot,
            ) {
                self.slot = slot;
            }
        }
        if button(
            &self.font,
            "CONTINUE SELECTED SLOT",
            Rect::new(97., 763., 390., 38.),
            false,
        ) {
            self.load();
        }
        label(&self.font, "NATIVE LINUX / OFFLINE / EPOCH 01", 97., 885.);
        label(&self.font, "OBSERVATION ARRESTS LOCAL TIME.", 879., 823.);
        label(&self.font, "ABSENCE PERMITS CHANGE.", 879., 846.);
        if get_time() < self.toast_until {
            wrapped(&self.font, &self.toast, 97., 829., 680., 12, amber());
        }
    }
}
pub async fn run(options: crate::cli::WindowOptions) {
    let crate::cli::WindowOptions {
        quick,
        engineering,
        capture,
        probe,
        windowed,
        ui_scale,
        language,
        theme,
        tutorial: practice,
    } = options;
    CAPTURE_MODE.store(capture.is_some(), std::sync::atomic::Ordering::Relaxed);
    let font =
        load_ttf_font_from_bytes(include_bytes!("../assets/Mono.ttf")).expect("Bundled font");
    let mut preferences = if capture.is_some() {
        preferences::Preferences::default()
    } else {
        preferences::Preferences::load()
    };
    if let Some(scale) = ui_scale {
        preferences.ui_scale = scale;
    }
    if let Some(language) = language {
        preferences.language = language;
    }
    if let Some(theme) = theme {
        preferences.theme = theme;
    }
    let mut a = App {
        ui_pan: vec2(0.5, 0.5),
        ui_drag: None,
        last_event: String::new(),
        ephemeral: engineering,
        campaign: None,
        tutorial: None,
        practice_view: None,
        design: DesignUi {
            favorites: preferences.favorites.clone(),
            file: absence::save::data_dir()
                .parent()
                .unwrap()
                .join("blueprints/module.json")
                .display()
                .to_string(),
            ..Default::default()
        },
        preferences,
        game: if engineering {
            crate::cli::engineering_fixture().expect("Engineering fixture")
        } else {
            Game::new(7421)
        },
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
        fullscreen: !windowed,
    };
    if practice {
        a.enter_tutorial();
    }
    let mut frame = 0;
    let mut last_pointer = mouse();
    let mut last_activity = get_time();
    let mut capture_target: Option<RenderTarget> = None;
    loop {
        frame += 1;
        display::begin_controls(probe.is_some());
        theme::set(a.preferences.theme);
        loc::set_language(a.preferences.language);
        let (fw, fh) = macroquad::miniquad::window::screen_size();
        if capture.is_some()
            && capture_target
                .as_ref()
                .is_none_or(|t| t.texture.width() != fw || t.texture.height() != fh)
        {
            capture_target = Some(render_target(fw as u32, fh as u32));
        }
        let view = absence::presentation::Viewport::new(
            [fw, fh],
            screen_dpi_scale(),
            a.preferences.ui_scale,
            [a.ui_pan.x, a.ui_pan.y],
        );
        display::set_viewport(view);
        set_camera(&display::camera(view, capture_target.clone()));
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
        if a.design.lab_remaining > 0 {
            a.lab_slice();
        }
        if capture.is_none() {
            if let Some(event) = a.game.events.last().cloned()
                && event != a.last_event
            {
                a.last_event = event.clone();
                if a.preferences.notifications {
                    a.message(event);
                }
            }
            a.input();
        }
        UI_BLOCKED.store(
            a.overlay != Overlay::None || display::navigation_hit(),
            std::sync::atomic::Ordering::Relaxed,
        );
        if a.title {
            a.title_screen();
        } else {
            clear_background(bg());
            UI_BLOCKED.store(
                a.overlay != Overlay::None || display::navigation_hit(),
                std::sync::atomic::Ordering::Relaxed,
            );
            a.top();
            a.sidebar();
            a.map();
            a.toolbar();
            a.inspector();
            a.footer();
            a.tutorial_panel();
            UI_BLOCKED.store(
                display::navigation_hit(),
                std::sync::atomic::Ordering::Relaxed,
            );
            if a.modal() {
                break;
            }
            if capture.is_none()
                && !a.ephemeral
                && now - a.autosave > 60.
                && a.overlay == Overlay::None
            {
                a.persist();
                a.autosave = now;
            }
        }
        if a.title {
            UI_BLOCKED.store(
                display::navigation_hit(),
                std::sync::atomic::Ordering::Relaxed,
            );
            if a.modal() {
                break;
            }
        }
        a.ui_navigation(capture_target.clone());
        if let Some(ref path) = probe
            && frame % 5 == 0
        {
            a.display_snapshot(path);
        }

        if let Some(ref target) = capture_target {
            set_default_camera();
            clear_background(bg());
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
                let names: &[&str] = if practice {
                    &[
                        "practice-intro",
                        "practice-extraction",
                        "practice-flow",
                        "practice-power",
                        "practice-absence",
                        "practice-collection",
                        "practice-research",
                        "practice-complete",
                    ]
                } else {
                    &[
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
                        "universe",
                        "branches",
                        "blueprints",
                        "catalog",
                        "statistics",
                        "events",
                        "engineering-trials",
                        "construction-guide",
                        "engineering-guide",
                        "settings",
                        "lab",
                        "power-grids",
                        "configuration",
                        "experiment",
                        "comparison",
                        "logistics",
                        "blueprint-preview",
                    ]
                };
                if let Some(name) = names.get(stage - 1) {
                    std::fs::create_dir_all(directory).expect("Render output directory");
                    capture_target
                        .as_ref()
                        .unwrap()
                        .texture
                        .get_texture_data()
                        .export_png(&format!("{directory}/{stage:02}-{name}.png"));
                }
                if practice {
                    if stage >= absence::tutorial::STEPS {
                        break;
                    }
                    a.capture_practice_step(stage);
                } else {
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
                        14 => {
                            a.game = crate::cli::engineering_fixture()
                                .expect("Distributed campaign fixture");
                            a.game.step_mode = true;
                            a.overlay = Overlay::None;
                            a.observe(None);
                        }
                        15 => a.overlay = Overlay::Research,
                        16 => a.overlay = Overlay::Blueprints,
                        17 => a.overlay = Overlay::Catalog,
                        18 => a.overlay = Overlay::Statistics,
                        19 => a.overlay = Overlay::Events,
                        20 => {
                            a.overlay = Overlay::Contracts;
                            a.design.commission_tab = 1;
                        }
                        21 => {
                            a.overlay = Overlay::Guide;
                            a.design.guide_page = 1;
                        }
                        22 => a.design.guide_page = 2,
                        23 => {
                            a.overlay = Overlay::Settings;
                        }
                        24 => {
                            a.enter_lab();
                        }
                        25 => {
                            for (p, k) in [
                                (29 * SIZE + 27, Kind::PowerPole),
                                (29 * SIZE + 28, Kind::Solar),
                                (29 * SIZE + 29, Kind::Battery),
                                (30 * SIZE + 27, Kind::LabSource),
                                (30 * SIZE + 28, Kind::Furnace),
                                (30 * SIZE + 29, Kind::LabSink),
                                (29 * SIZE + 45, Kind::PowerPole),
                                (29 * SIZE + 46, Kind::Furnace),
                            ] {
                                a.game
                                    .command(Command::Build {
                                        world: 0,
                                        pos: p,
                                        kind: k,
                                        dir: 0,
                                    })
                                    .expect("Lab fixture structure");
                            }
                            a.game
                                .command(Command::Load {
                                    world: 0,
                                    pos: 29 * SIZE + 46,
                                    resource: Resource::Ferrite,
                                })
                                .expect("Isolated consumer input");
                            a.game
                                .command(Command::GridMode {
                                    world: 0,
                                    local: true,
                                })
                                .unwrap();
                            a.design.lab_result = Some(a.game.run_experiment(1000).unwrap());
                            a.overlay = Overlay::Power;
                        }
                        26 => {
                            a.selected = Some(30 * SIZE + 28);
                            a.overlay = Overlay::Configure;
                        }
                        27 => a.overlay = Overlay::Lab,
                        28 => {
                            a.design.lab_a = a.design.lab_result.clone();
                            a.game
                                .command(Command::LabConditions {
                                    world: 0,
                                    solar: 6,
                                    smelting: 2,
                                })
                                .unwrap();
                            a.design.lab_result = Some(a.game.run_experiment(1000).unwrap());
                            a.design.lab_b = a.design.lab_result.clone();
                        }
                        29 => {
                            a.overlay = Overlay::None;
                            a.design.layer = 1;
                            a.selected = None;
                        }
                        30 => {
                            a.design.layer = 0;
                            a.design.preview = Some(a.game.blueprints[0].clone());
                        }
                        _ => break,
                    }
                }
            }
        }
        if is_quit_requested() {
            if a.tutorial.is_some() {
                a.leave_tutorial();
            }
            if a.game.lab {
                a.leave_lab();
            }
            if capture.is_some() {
                break;
            }
            if !a.title && !a.ephemeral {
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
        if capture.is_none() && a.design.lab_remaining == 0 && get_time() - last_activity > 2. {
            std::thread::sleep(std::time::Duration::from_millis(75));
        }
        next_frame().await;
    }
}
static UI_BLOCKED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

static CAPTURE_MODE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
