use absence::presentation::{CANVAS, Viewport};
fn close(a: f32, b: f32) {
    assert!((a - b).abs() < 0.001, "{a} != {b}");
}
#[test]
fn dpi_ui_zoom_and_window_size_share_one_invertible_pointer_transform() {
    for dpi in [1.0, 1.25, 1.5, 2.0] {
        for framebuffer in [
            [1920.0, 1200.0],
            [1251.0, 937.0],
            [3840.0, 2160.0],
            [800.0, 600.0],
        ] {
            for scale in [75, 100, 125, 150, 175, 200] {
                let v = Viewport::new(framebuffer, dpi, scale, [0.37, 0.61]);
                for point in [[0.0, 0.0], [250.0, 301.0], [1148.0, 742.0], CANVAS] {
                    let pixel = v.to_pixel(point);
                    let logical = pixel.map(|p| p / dpi);
                    let hit = v.from_pixel(logical.map(|p| p * dpi));
                    close(hit[0], point[0]);
                    close(hit[1], point[1]);
                }
                for size in [11, 12, 16, 28, 64] {
                    let (raster, compensation) = v.font(size);
                    close(compensation / dpi * v.pixels_per_unit, 1.0);
                    let physical = (raster as f32 * dpi).ceil();
                    assert!((physical - size as f32 * v.pixels_per_unit).abs() <= dpi + 1.0);
                }
            }
        }
    }
}
#[test]
fn zoom_never_changes_native_framebuffer_and_scroll_reaches_all_canvas_edges() {
    for scale in [75, 100, 125, 150, 200] {
        let a = Viewport::new([1920.0, 1200.0], 1.5, scale, [0.0, 0.0]);
        let b = Viewport::new([1920.0, 1200.0], 1.5, scale, [1.0, 1.0]);
        assert_eq!(a.framebuffer, [1920.0, 1200.0]);
        if scale <= 100 {
            assert_eq!(a.overflow, [0.0, 0.0]);
        }
        if scale > 100 {
            close(a.to_pixel([0.0, 0.0])[0], 0.0);
            close(b.to_pixel(CANVAS)[0], 1920.0);
        }
        let snapped = a.to_pixel(a.snap([248.3, 114.6]));
        close(snapped[0], snapped[0].round());
        close(snapped[1], snapped[1].round());
        close(
            a.stroke(1.0) * a.pixels_per_unit,
            (a.stroke(1.0) * a.pixels_per_unit).round(),
        );
    }
}
