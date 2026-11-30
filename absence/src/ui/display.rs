use super::*;
use absence::presentation::Viewport;
use std::cell::{Cell, RefCell};
thread_local! {
    static CONTROLS: RefCell<Option<Vec<(String, Rect)>>> = const { RefCell::new(None) };
    static VIEW: Cell<Viewport> = Cell::new(Viewport::new([W,H],1.0,100,[0.5,0.5]));
}
pub(super) fn begin_controls(enabled: bool) {
    CONTROLS.with_borrow_mut(|controls| {
        if enabled {
            controls.get_or_insert_with(Vec::new).clear();
        } else {
            *controls = None;
        }
    });
}
pub(super) fn record_control(name: &str, rect: Rect, blocked: bool) {
    if !blocked {
        CONTROLS.with_borrow_mut(|controls| {
            if let Some(controls) = controls {
                controls.push((name.to_string(), rect));
            }
        });
    }
}
pub(super) fn viewport() -> Viewport {
    VIEW.get()
}
pub(super) fn set_viewport(view: Viewport) {
    VIEW.set(view);
}
pub(super) fn camera(view: Viewport, target: Option<RenderTarget>) -> Camera2D {
    let p = view.pixels_per_unit;
    let mut camera = Camera2D::from_display_rect(Rect::new(
        -view.origin[0] / p,
        -view.origin[1] / p,
        view.framebuffer[0] / p,
        view.framebuffer[1] / p,
    ));
    if target.is_none() {
        camera.zoom.y = -camera.zoom.y;
    }
    camera.render_target = target;
    camera
}
pub(super) fn measured(font: &Font, s: &str, size: u16) -> TextDimensions {
    let (size, scale) = viewport().font(size);
    measure_text(s, Some(font), size, scale)
}
// Snap filled rectangle edges and axis-aligned strokes to framebuffer pixels.
// Diagonals retain their geometry and use an integer physical stroke width.
pub(super) fn draw_rectangle(x: f32, y: f32, w: f32, h: f32, color: Color) {
    let v = viewport();
    let a = v.snap([x, y]);
    let b = v.snap([x + w, y + h]);
    macroquad::shapes::draw_rectangle(a[0], a[1], b[0] - a[0], b[1] - a[1], color);
}
pub(super) fn draw_line(
    mut x1: f32,
    mut y1: f32,
    mut x2: f32,
    mut y2: f32,
    width: f32,
    color: Color,
) {
    let v = viewport();
    let width = v.stroke(width);
    let offset = if (width * v.pixels_per_unit).round() as i32 % 2 == 0 {
        0.0
    } else {
        0.5
    };
    if x1 == x2 || y1 == y2 {
        let a = v.to_pixel([x1, y1]);
        let b = v.to_pixel([x2, y2]);
        let a = v.from_pixel([a[0].floor() + offset, a[1].floor() + offset]);
        let b = v.from_pixel([b[0].floor() + offset, b[1].floor() + offset]);
        (x1, y1, x2, y2) = (a[0], a[1], b[0], b[1]);
    }
    macroquad::shapes::draw_line(x1, y1, x2, y2, width, color);
}
pub(super) fn draw_rectangle_lines(x: f32, y: f32, w: f32, h: f32, width: f32, color: Color) {
    let v = viewport();
    let width = v.stroke(width);
    let offset = if (width * v.pixels_per_unit).round() as i32 % 2 == 0 {
        0.0
    } else {
        0.5
    };
    let a = v.to_pixel([x, y]);
    let b = v.to_pixel([x + w, y + h]);
    let a = v.from_pixel(a.map(|p| p.floor() + offset));
    let b = v.from_pixel(b.map(|p| p.floor() + offset));
    // Retain the original joined outline and one geometry submission per box.
    macroquad::shapes::draw_rectangle_lines(a[0], a[1], b[0] - a[0], b[1] - a[1], width, color);
}

pub(super) fn navigation_hit() -> bool {
    let v = viewport();
    let (x, y) = mouse_position();
    let x = x * v.dpi;
    let y = y * v.dpi;
    (v.overflow[0] > 0.0 && y >= v.framebuffer[1] - 24.0)
        || (v.overflow[1] > 0.0 && x >= v.framebuffer[0] - 24.0)
}
impl App {
    pub(super) fn set_ui_scale(&mut self, scale: u16) {
        self.preferences.ui_scale = scale.clamp(75, 200);
        self.save_preferences();
    }
    pub(super) fn ui_navigation(&mut self, target: Option<RenderTarget>) {
        let view = viewport();
        if view.overflow == [0.0, 0.0] {
            return;
        }
        let (mx, my) = mouse_position();
        let pointer = vec2(mx, my) * view.dpi;
        if !CAPTURE_MODE.load(std::sync::atomic::Ordering::Relaxed)
            && is_mouse_button_down(MouseButton::Middle)
        {
            if let Some(previous) = self.ui_drag {
                let delta = pointer - previous;
                if view.overflow[0] > 0.0 {
                    self.ui_pan.x = (self.ui_pan.x - delta.x / view.overflow[0]).clamp(0.0, 1.0);
                }
                if view.overflow[1] > 0.0 {
                    self.ui_pan.y = (self.ui_pan.y - delta.y / view.overflow[1]).clamp(0.0, 1.0);
                }
            }
            self.ui_drag = Some(pointer);
        } else {
            self.ui_drag = None;
        }
        // Navigation is drawn in window pixels, outside the zoomed canvas, so
        // it remains reachable even at 200% or in a small window.
        let pixel_view = Viewport {
            pixels_per_unit: 1.0,
            origin: [0.0; 2],
            overflow: [0.0; 2],
            ..view
        };
        set_viewport(pixel_view);
        set_camera(&camera(pixel_view, target));
        let [w, h] = view.framebuffer;
        for axis in 0..2 {
            if view.overflow[axis] <= 0.0 {
                continue;
            }
            let r = if axis == 0 {
                Rect::new(24., h - 20., w - 48., 12.)
            } else {
                Rect::new(w - 20., 24., 12., h - 48.)
            };
            draw_rectangle(r.x, r.y, r.w, r.h, panel());
            box_border(r, edge());
            let fraction = if axis == 0 {
                self.ui_pan.x
            } else {
                self.ui_pan.y
            };
            let extent = if axis == 0 { r.w } else { r.h };
            let thumb = (extent * view.framebuffer[axis]
                / (view.framebuffer[axis] + view.overflow[axis]))
                .max(24.0);
            let start = fraction * (extent - thumb);
            let handle = if axis == 0 {
                Rect::new(r.x + start, r.y, thumb, r.h)
            } else {
                Rect::new(r.x, r.y + start, r.w, thumb)
            };
            draw_rectangle(handle.x, handle.y, handle.w, handle.h, accent());
            if !CAPTURE_MODE.load(std::sync::atomic::Ordering::Relaxed)
                && r.contains(pointer)
                && (is_mouse_button_down(MouseButton::Left)
                    || is_mouse_button_pressed(MouseButton::Left))
            {
                let p = if axis == 0 {
                    pointer.x - r.x
                } else {
                    pointer.y - r.y
                };
                let value = ((p - thumb / 2.0) / (extent - thumb)).clamp(0.0, 1.0);
                if axis == 0 {
                    self.ui_pan.x = value;
                } else {
                    self.ui_pan.y = value;
                }
            }
        }
        set_viewport(view);
    }
}

fn segments(radius: f32) -> u8 {
    (radius * viewport().pixels_per_unit)
        .sqrt()
        .mul_add(6.0, 0.0)
        .ceil()
        .clamp(24.0, 192.0) as u8
}
pub(super) fn draw_circle_lines(x: f32, y: f32, r: f32, width: f32, color: Color) {
    macroquad::shapes::draw_poly_lines(x, y, segments(r), r, 0.0, viewport().stroke(width), color);
}
pub(super) fn draw_ellipse_lines(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    rotation: f32,
    width: f32,
    color: Color,
) {
    let count = segments(w.max(h));
    let (sin, cos) = rotation.to_radians().sin_cos();
    let point = |i: u8| {
        let a = i as f32 / count as f32 * std::f32::consts::TAU;
        let (s, c) = a.sin_cos();
        vec2(x + w * c * cos - h * s * sin, y + w * c * sin + h * s * cos)
    };
    for i in 0..count {
        let a = point(i);
        let b = point(i + 1);
        draw_line(a.x, a.y, b.x, b.y, width, color);
    }
}

impl App {
    pub(super) fn display_snapshot(&self, directory: &str) {
        let result = (|| -> Result<(), String> {
            let path = std::path::Path::new(directory);
            std::fs::create_dir_all(path).map_err(|e| e.to_string())?;
            let v = viewport();
            let (x, y) = mouse_position();
            let pixel = [x * v.dpi, y * v.dpi];
            let ui = v.from_pixel(pixel);
            // Capture the presented surface externally (for example with grim).
            // Diagnostics never create a low-resolution intermediate render target.
            let digest = |game: &Game| -> u64 {
                serde_json::to_vec(game)
                    .unwrap_or_default()
                    .iter()
                    .fold(0xcbf29ce484222325u64, |h, b| {
                        (h ^ *b as u64).wrapping_mul(0x100000001b3)
                    })
            };
            let metadata = serde_json::json!({
                "framebuffer":v.framebuffer,"logical":macroquad::miniquad::window::logical_size(),"dpi":v.dpi,"ui_scale":self.preferences.ui_scale,"pixels_per_unit":v.pixels_per_unit,"origin":v.origin,"overflow":v.overflow,"mouse_logical":[x,y],"mouse_pixel":pixel,"mouse_ui":ui,"map_hit":self.tile().is_some(),"observed":self.game.observed,"selected":self.selected,"fullscreen":self.fullscreen,"viewport_pixels":macroquad::miniquad::window::screen_size(),
                "title":self.title,"overlay":format!("{:?}",self.overlay),"language":self.preferences.language,"theme":self.preferences.theme,
                "tutorial_step":self.tutorial.as_ref().map(|t|t.step),"tutorial_ready":self.tutorial.as_ref().is_some_and(|t|t.ready(&self.game)),
                "game_digest":digest(&self.game).to_string(),"held_digest":self.tutorial.as_ref().map(|t|digest(&t.held).to_string()),
                "controls":CONTROLS.with_borrow(|controls| controls.as_ref().map(|controls| controls.iter().map(|(name,r)| serde_json::json!({"label":name,"rect":[r.x,r.y,r.w,r.h]})).collect::<Vec<_>>())),
                "camera":[self.camera.x,self.camera.y],"map_zoom":self.zoom,"paused":self.game.paused,
            });
            let temporary = path.join("metrics.tmp");
            std::fs::write(
                &temporary,
                serde_json::to_vec_pretty(&metadata).map_err(|e| e.to_string())?,
            )
            .map_err(|e| e.to_string())?;
            std::fs::rename(temporary, path.join("metrics.json")).map_err(|e| e.to_string())
        })();
        if let Err(error) = result {
            eprintln!("Display diagnostics: {error}");
        }
    }
}
