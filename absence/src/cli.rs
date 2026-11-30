mod engineering;
use absence::{save, sim::*};
pub fn handle(args: &[String]) -> bool {
    let result = match args[0].as_str() {
        "--help" | "-h" => {
            println!(
                "ABSENCE: The Unobserved\n\n  absence                  Open the universe menu\n  absence --play           Start immediately with seed 7421\n  absence --play-engineering Open a verified four-world campaign fixture\n  absence --tutorial       Open isolated guided practice\n  absence --language en|ru Set interface language\n  absence --theme foundry|paper|classic Set visual theme\n  absence --windowed       Open a resizable window\n  absence --ui-scale N     Set interface zoom (75-200%)\n  absence --display-check DIR Export live native framebuffer/coordinate diagnostics\n  absence --diagnostics    Report environment and save paths\n  absence --benchmark      Measure a 4,096-structure headless universe\n  absence --benchmark-engineering Measure four-world local-grid factories\n  absence --verify-scenario Run the first-epoch engineering scenario\n  absence --verify-engineering Run three v0.3 campaign strategies\n  absence --headless N     Run N deterministic ticks (no window)\n\nNo background service is installed. Close the window to stop simulation."
            );
            Ok(())
        }
        "--diagnostics" => {
            println!(
                "ABSENCE {}\nRenderer: Macroquad / Miniquad (Wayland, X11 fallback)\nSimulation: deterministic, integer, 10 TPS\nSaves: {}\nWayland available: {}\nHyprland available: {}\nBackground simulation: disabled\nSystem configuration changes: none",
                env!("CARGO_PKG_VERSION"),
                save::data_dir().display(),
                std::env::var_os("WAYLAND_DISPLAY").is_some(),
                std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some()
            );
            Ok(())
        }
        "--headless" => {
            match args
                .get(1)
                .and_then(|n| n.parse::<u32>().ok())
                .filter(|n| *n <= 1_000_000)
            {
                Some(n) => {
                    let mut g = Game::new(7421);
                    g.observed = None;
                    g.advance(n);
                    println!(
                        "Global ticks: {}. World ticks: {}, {}",
                        g.ticks, g.worlds[0].ticks, g.worlds[1].ticks
                    );
                    Ok(())
                }
                None => Err("Expected a tick count from 0 to 1000000".into()),
            }
        }
        "--benchmark" => {
            let mut g = Game::new(42);
            g.observed = None;
            g.cargo.0 = [0; 7];
            for w in 0..2 {
                g.observed = Some(w);
                for p in 0..2048 {
                    g.cargo.add(Resource::Alloy, 1);
                    g.command(Command::Build {
                        world: w,
                        pos: p,
                        kind: Kind::Conveyor,
                        dir: 0,
                    })
                    .unwrap();
                    g.worlds[w]
                        .buildings
                        .get_mut(&p)
                        .unwrap()
                        .input
                        .add(Resource::Ferrite, 1);
                }
            }
            g.observed = None;
            let n = g.total_items();
            let now = std::time::Instant::now();
            g.advance(2000);
            let secs = now.elapsed().as_secs_f64();
            assert_eq!(g.total_items(), n);
            println!(
                "4096 conveyor structures / 2 worlds / 2000 ticks\nElapsed: {secs:.3} s\nMean tick: {:.3} ms\nThroughput: {:.0} ticks/s\nItem conservation: passed",
                secs * 1000. / 2000.,
                2000. / secs
            );
            Ok(())
        }
        "--verify-scenario" => scenario(),
        "--verify-engineering" => engineering::verify(),
        "--benchmark-engineering" => engineering::benchmark(),
        _ => Err(format!("Unknown argument '{}'. Use --help.", args[0])),
    };
    if let Err(e) = result {
        eprintln!("{e}");
        std::process::exit(1);
    }
    true
}
fn cmd(g: &mut Game, c: Command) -> Result<(), String> {
    g.command(c).map(|_| ())
}
fn build(g: &mut Game, w: usize, p: usize, k: Kind) -> Result<(), String> {
    cmd(g, Command::Observe(Some(w)))?;
    cmd(
        g,
        Command::Build {
            world: w,
            pos: p,
            kind: k,
            dir: 0,
        },
    )
}
fn mine(g: &mut Game, w: usize, r: Resource, minimum: u32) -> Result<(), String> {
    cmd(g, Command::Observe(Some(w)))?;
    while g.cargo.get(r) < minimum {
        let p = g.worlds[w]
            .deposits
            .iter()
            .position(|d| d.as_ref().is_some_and(|d| d.resource == r && d.amount >= 3))
            .ok_or("No deposit")?;
        cmd(g, Command::Harvest { world: w, pos: p })?;
    }
    Ok(())
}
fn alloys(g: &mut Game, n: u32) -> Result<(), String> {
    while g.cargo.get(Resource::Alloy) < n {
        mine(g, 0, Resource::Ferrite, 2)?;
        mine(g, 0, Resource::Carbon, 1)?;
        cmd(g, Command::Handcraft(Resource::Alloy))?;
    }
    Ok(())
}
pub fn scenario_game() -> Result<Game, String> {
    let mut g = Game::new(7421);
    // Build real extract -> conveyor -> furnace -> storage chains using player commands.
    for w in 0..2 {
        alloys(&mut g, 27)?;
        let start = 29 * 64 + 26;
        let stride = if w == 0 { 1 } else { SIZE };
        let generator = if w == 0 { start + SIZE } else { start + 1 };
        for (p, k) in [
            (start, Kind::Extractor),
            (start + stride, Kind::Conveyor),
            (start + 2 * stride, Kind::Furnace),
            (start + 3 * stride, Kind::Storage),
            (generator, Kind::Generator),
        ] {
            build(&mut g, w, p, k)?;
            if w == 1 {
                cmd(&mut g, Command::Rotate { world: w, pos: p })?;
            }
        }
        mine(&mut g, w, Resource::Carbon, 10)?;
        cmd(
            &mut g,
            Command::Load {
                world: w,
                pos: generator,
                resource: Resource::Carbon,
            },
        )?;
        cmd(&mut g, Command::Observe(Some(1 - w)))?;
        g.advance(400);
    }
    cmd(&mut g, Command::Observe(Some(0)))?;
    cmd(
        &mut g,
        Command::Collect {
            world: 0,
            pos: 29 * 64 + 29,
        },
    )?;
    alloys(&mut g, 12)?;
    cmd(&mut g, Command::Research)?;
    let assembler = 32 * 64 + 30;
    build(&mut g, 0, assembler, Kind::Assembler)?;
    cmd(
        &mut g,
        Command::Recipe {
            world: 0,
            pos: assembler,
            recipe: 2,
        },
    )?;
    mine(&mut g, 0, Resource::Silicate, 6)?;
    cmd(
        &mut g,
        Command::Load {
            world: 0,
            pos: assembler,
            resource: Resource::Silicate,
        },
    )?;
    cmd(
        &mut g,
        Command::Load {
            world: 0,
            pos: assembler,
            resource: Resource::Conductor,
        },
    )?;
    cmd(
        &mut g,
        Command::Recipe {
            world: 0,
            pos: assembler,
            recipe: 2,
        },
    )?;
    cmd(&mut g, Command::Observe(Some(1)))?;
    g.advance(300);
    cmd(&mut g, Command::Research)?;
    for w in 0..2 {
        alloys(&mut g, 15)?;
        let p = 29 * SIZE + 26 + 4 * if w == 0 { 1 } else { SIZE };
        build(&mut g, w, p, Kind::Portal)?;
        if w == 1 {
            cmd(&mut g, Command::Rotate { world: w, pos: p })?;
        }
    }
    alloys(&mut g, 5)?;
    build(&mut g, 1, 34 * SIZE + 26, Kind::Storage)?;
    cmd(&mut g, Command::Observe(Some(0)))?;
    cmd(
        &mut g,
        Command::Link {
            world: 0,
            pos: 29 * 64 + 30,
            target_world: 1,
            target_pos: 33 * SIZE + 26,
        },
    )?;
    cmd(
        &mut g,
        Command::Filter {
            world: 0,
            pos: 29 * 64 + 30,
            resource: Some(Resource::Alloy),
        },
    )?;
    cmd(&mut g, Command::Observe(None))?;
    g.advance(1000);
    if !g.objective_complete() {
        return Err(format!(
            "Scenario goal incomplete: {} deliveries",
            g.delivered
        ));
    }
    Ok(g)
}
fn scenario() -> Result<(), String> {
    let mut g = scenario_game()?;
    let path = std::env::temp_dir().join(format!("absence-scenario-{}.json", std::process::id()));
    save::save(&g, &path)?;
    let (mut loaded, _) = save::load(&path)?;
    g.advance(200);
    loaded.advance(200);
    if serde_json::to_string(&g).unwrap() != serde_json::to_string(&loaded).unwrap() {
        return Err("Save roundtrip diverged".into());
    }
    let _ = std::fs::remove_file(path);
    println!(
        "First signal established using player commands.\nAlloy produced: Origin {}, Foundry {}\nCircuits fabricated: {}\nPortal deliveries: {}\nSave/load continuation: identical\nGoal: passed",
        g.worlds[0].produced.get(Resource::Alloy),
        g.worlds[1].produced.get(Resource::Alloy),
        g.worlds[0].produced.get(Resource::Circuit),
        g.delivered
    );
    Ok(())
}

pub fn engineering_fixture() -> Result<Game, String> {
    engineering::render_fixture()
}

#[derive(Default)]
pub struct WindowOptions {
    pub quick: bool,
    pub engineering: bool,
    pub capture: Option<String>,
    pub probe: Option<String>,
    pub windowed: bool,
    pub ui_scale: Option<u16>,
    pub language: Option<absence::localization::Language>,
    pub theme: Option<crate::ui::theme::Theme>,
    pub tutorial: bool,
}
pub fn window_options(args: &[String]) -> Result<Option<WindowOptions>, String> {
    if args.first().is_some_and(|s| {
        ![
            "--play",
            "--play-engineering",
            "--render-check",
            "--windowed",
            "--ui-scale",
            "--display-check",
            "--language",
            "--theme",
            "--tutorial",
        ]
        .contains(&s.as_str())
    }) {
        return Ok(None);
    }
    let mut options = WindowOptions::default();
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--play" => options.quick = true,
            "--play-engineering" => {
                options.quick = true;
                options.engineering = true;
            }
            "--windowed" => options.windowed = true,
            "--tutorial" => options.tutorial = true,
            "--language" => {
                options.language = Some(match args.next().map(String::as_str) {
                    Some("en") => absence::localization::Language::English,
                    Some("ru") => absence::localization::Language::Russian,
                    _ => return Err("Language must be en or ru".into()),
                })
            }
            "--theme" => {
                options.theme = Some(match args.next().map(String::as_str) {
                    Some("foundry") => crate::ui::theme::Theme::Foundry,
                    Some("paper") => crate::ui::theme::Theme::Blueprint,
                    Some("classic") => crate::ui::theme::Theme::Classic,
                    _ => return Err("Theme must be foundry, paper or classic".into()),
                })
            }
            "--render-check" => {
                options.capture = Some(
                    args.next()
                        .ok_or("Expected render output directory")?
                        .clone(),
                )
            }
            "--display-check" => {
                options.probe = Some(
                    args.next()
                        .ok_or("Expected display diagnostics directory")?
                        .clone(),
                );
                options.quick = true;
                options.engineering = true;
            }
            "--ui-scale" => {
                options.ui_scale = Some(
                    args.next()
                        .and_then(|s| s.parse::<u16>().ok())
                        .filter(|s| (75..=200).contains(s))
                        .ok_or("UI scale must be 75-200 percent")?,
                )
            }
            _ => return Err(format!("Unknown window option '{arg}'")),
        }
    }
    if options.capture.is_some() && options.probe.is_some() {
        return Err("Choose renderer exports or live display diagnostics, not both".into());
    }
    Ok(Some(options))
}
