//! Presentation coordinates. None of these values enter simulation rules.
pub const CANVAS: [f32; 2] = [1440.0, 900.0];
#[derive(Clone, Copy, Debug)]
pub struct Viewport {
    pub framebuffer: [f32; 2],
    pub dpi: f32,
    pub pixels_per_unit: f32,
    pub origin: [f32; 2],
    pub overflow: [f32; 2],
}
impl Viewport {
    pub fn new(framebuffer: [f32; 2], dpi: f32, scale: u16, pan: [f32; 2]) -> Self {
        let framebuffer = framebuffer.map(|v| v.max(1.0));
        let fit = (framebuffer[0] / CANVAS[0]).min(framebuffer[1] / CANVAS[1]);
        let pixels_per_unit = fit * scale.clamp(75, 200) as f32 / 100.0;
        let overflow = std::array::from_fn(|i| {
            let excess = CANVAS[i] * pixels_per_unit - framebuffer[i];
            if excess > 0.5 { excess } else { 0.0 }
        });
        let origin = std::array::from_fn(|i| {
            if overflow[i] > 0.0 {
                -overflow[i] * pan[i].clamp(0.0, 1.0)
            } else {
                (framebuffer[i] - CANVAS[i] * pixels_per_unit) / 2.0
            }
        });
        Self {
            framebuffer,
            dpi: dpi.max(0.1),
            pixels_per_unit,
            origin,
            overflow,
        }
    }
    pub fn to_pixel(self, point: [f32; 2]) -> [f32; 2] {
        std::array::from_fn(|i| self.origin[i] + point[i] * self.pixels_per_unit)
    }
    pub fn from_pixel(self, point: [f32; 2]) -> [f32; 2] {
        std::array::from_fn(|i| (point[i] - self.origin[i]) / self.pixels_per_unit)
    }
    pub fn snap(self, point: [f32; 2]) -> [f32; 2] {
        self.from_pixel(self.to_pixel(point).map(f32::round))
    }
    /// Macroquad rasterizes font_size * DPI. Compensate the camera afterwards
    /// so each atlas texel covers exactly one framebuffer pixel, not a stretched
    /// approximation of the design font. Measurement uses these same parameters.
    pub fn font(self, size: u16) -> (u16, f32) {
        let logical = (size as f32 * self.pixels_per_unit / self.dpi)
            .round()
            .max(1.0) as u16;
        (logical, self.dpi / self.pixels_per_unit)
    }
    pub fn stroke(self, width: f32) -> f32 {
        (width * self.pixels_per_unit).round().max(1.0) / self.pixels_per_unit
    }
}
