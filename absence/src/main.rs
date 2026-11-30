mod cli;
mod ui;
use macroquad::prelude::*;
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if cli::handle(&args) {
        return;
    }
    let quick = args
        .iter()
        .any(|a| a == "--play" || a == "--play-engineering");
    macroquad::Window::from_config(
        Conf {
            window_title: "ABSENCE: The Unobserved".into(),
            window_width: 1440,
            window_height: 900,
            high_dpi: false,
            window_resizable: true,
            fullscreen: true,
            platform: macroquad::miniquad::conf::Platform {
                linux_backend: macroquad::miniquad::conf::LinuxBackend::WaylandWithX11Fallback,
                swap_interval: Some(1),
                ..Default::default()
            },
            ..Default::default()
        },
        ui::run(
            quick,
            args.iter().any(|a| a == "--play-engineering"),
            args.windows(2)
                .find(|pair| pair[0] == "--render-check")
                .map(|pair| pair[1].clone()),
        ),
    );
}
