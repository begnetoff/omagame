mod cli;
mod ui;
use macroquad::prelude::*;
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let options = match cli::window_options(&args) {
        Ok(Some(options)) => options,
        Ok(None) => {
            cli::handle(&args);
            return;
        }
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(1);
        }
    };
    macroquad::Window::from_config(
        Conf {
            window_title: "ABSENCE: The Unobserved".into(),
            window_width: 1440,
            window_height: 900,
            high_dpi: true,
            window_resizable: true,
            fullscreen: !options.windowed,
            platform: macroquad::miniquad::conf::Platform {
                linux_backend: macroquad::miniquad::conf::LinuxBackend::WaylandWithX11Fallback,
                swap_interval: Some(1),
                ..Default::default()
            },
            ..Default::default()
        },
        ui::run(options),
    );
}
