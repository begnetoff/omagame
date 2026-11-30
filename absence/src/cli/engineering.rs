use super::*;
use absence::{
    blueprint::{self, Settings},
    technology::Branch,
};
fn ensure(g: &mut Game, r: Resource, amount: u32) -> Result<(), String> {
    match r {
        Resource::Ferrite | Resource::Carbon | Resource::Silicate | Resource::Crystal => {
            mine(g, 0, r, amount)
        }
        Resource::Alloy => alloys(g, amount),
        Resource::Conductor => {
            while g.cargo.get(r) < amount {
                alloys(g, 1)?;
                mine(g, 0, Resource::Silicate, 1)?;
                cmd(g, Command::Handcraft(r))?;
            }
            Ok(())
        }
        Resource::Circuit => {
            while g.cargo.get(r) < amount {
                fabricate(g, "circuits", 5)?;
            }
            Ok(())
        }
    }
}
fn funded_build(g: &mut Game, w: usize, p: usize, kind: Kind) -> Result<(), String> {
    for (r, n) in kind.cost().into_iter().rev() {
        ensure(g, r, n)?;
    }
    build(g, w, p, kind)
}
fn configure(
    g: &mut Game,
    w: usize,
    p: usize,
    change: impl FnOnce(&mut Settings),
) -> Result<(), String> {
    cmd(g, Command::Observe(Some(w)))?;
    let mut settings = Settings::capture(&g.worlds[w].buildings[&p], g);
    change(&mut settings);
    cmd(
        g,
        Command::Configure {
            world: w,
            pos: p,
            settings,
        },
    )
}
fn fabricate(g: &mut Game, id: &str, amount: u32) -> Result<(), String> {
    let p = 32 * SIZE + 30;
    let recipe = g
        .recipes
        .iter()
        .position(|r| r.id == id)
        .ok_or("Missing scenario recipe")?;
    let resource = g.recipes[recipe].outputs[0].0;
    cmd(g, Command::Observe(Some(0)))?;
    cmd(
        g,
        Command::Recipe {
            world: 0,
            pos: p,
            recipe,
        },
    )?;
    let target = g.worlds[0].produced.get(resource) + amount;
    for _ in 0..30 {
        if g.worlds[0].produced.get(resource) >= target {
            return Ok(());
        }
        for (r, _) in g.recipes[recipe].inputs.clone() {
            ensure(g, r, 10)?;
            cmd(g, Command::Observe(Some(0)))?;
            if g.worlds[0].buildings[&p].input_room_for(r, &g.recipes) > 0 {
                cmd(
                    g,
                    Command::Load {
                        world: 0,
                        pos: p,
                        resource: r,
                    },
                )?;
            }
        }
        ensure(g, Resource::Carbon, 10)?;
        cmd(g, Command::Observe(Some(0)))?;
        let generator = 30 * SIZE + 26;
        if g.worlds[0].buildings[&generator].input_room() > 0 {
            cmd(
                g,
                Command::Load {
                    world: 0,
                    pos: generator,
                    resource: Resource::Carbon,
                },
            )?;
        }
        cmd(g, Command::Observe(None))?;
        g.advance(200);
        cmd(g, Command::Observe(Some(0)))?;
        while g.worlds[0].buildings[&p].output.total() > 0 {
            cmd(g, Command::Collect { world: 0, pos: p })?;
        }
    }
    Err("Scenario fabrication stalled".into())
}
pub(super) fn prepared() -> Result<Game, String> {
    let mut g = scenario_game()?;
    fabricate(&mut g, "conductors", 10)?;
    fabricate(&mut g, "circuits", 7)?;
    for branch in [
        Branch::Logistics,
        Branch::Power,
        Branch::Precision,
        Branch::Exploration,
    ] {
        cmd(&mut g, Command::Discover(branch))?;
    }
    g.validate()?;
    Ok(g)
}
fn continuation(g: &mut Game, tag: &str) -> Result<(), String> {
    let path = std::env::temp_dir().join(format!("absence-v3-{tag}-{}.json", std::process::id()));
    save::save(g, &path)?;
    let (mut loaded, _) = save::load(&path)?;
    g.advance(200);
    loaded.advance(200);
    let _ = std::fs::remove_file(path);
    if serde_json::to_string(g).unwrap() != serde_json::to_string(&loaded).unwrap() {
        return Err(format!("{tag}: save continuation diverged"));
    }
    g.validate()
}
fn specialist(mut g: Game) -> Result<(), String> {
    configure(&mut g, 0, 29 * SIZE + 26, |s| s.enabled = false)?;
    configure(&mut g, 0, 29 * SIZE + 28, |s| s.enabled = false)?;
    let origin_start = g.worlds[0].produced.get(Resource::Alloy);
    let foundry_start = g.worlds[1].produced.get(Resource::Alloy);
    let p = 30 * SIZE + 40;
    for (w, pos, kind) in [
        (0, p, Kind::Portal),
        (1, p, Kind::Portal),
        (1, p + 1, Kind::Furnace),
        (1, p + 2, Kind::Storage),
    ] {
        funded_build(&mut g, w, pos, kind)?;
    }
    cmd(&mut g, Command::Observe(Some(0)))?;
    cmd(
        &mut g,
        Command::Link {
            world: 0,
            pos: p,
            target_world: 1,
            target_pos: p,
        },
    )?;
    ensure(&mut g, Resource::Ferrite, 20)?;
    for _ in 0..2 {
        cmd(
            &mut g,
            Command::Load {
                world: 0,
                pos: p,
                resource: Resource::Ferrite,
            },
        )?;
    }
    cmd(&mut g, Command::Observe(None))?;
    g.advance(180);
    let before = g.worlds[1].produced.get(Resource::Alloy);
    if before == 0 || g.worlds[1].stats.import_sources[0].get(Resource::Ferrite) == 0 {
        return Err(format!(
            "Specialist import line stalled: Origin portal {:?}, Foundry portal {:?}, imported {:?}",
            g.worlds[0].buildings[&p],
            g.worlds[1].buildings[&p],
            g.worlds[1].stats.import_sources[0]
        ));
    }
    cmd(&mut g, Command::Observe(Some(1)))?;
    let module = blueprint::capture(&g, 1, p + 1, p + 2, "Foundry production module".into())?;
    for r in RESOURCES {
        ensure(&mut g, r, module.cost().get(r))?;
    }
    cmd(&mut g, Command::Observe(Some(1)))?;
    let stock = g.cargo.clone();
    cmd(
        &mut g,
        Command::PlaceBlueprint {
            world: 1,
            pos: p + 1 + 4 * SIZE,
            blueprint: module,
        },
    )?;
    cmd(&mut g, Command::Undo)?;
    if g.cargo != stock {
        return Err("Specialist grouped undo changed stock".into());
    }
    // A wrong output direction is recoverable without discarding the machine or its stock.
    cmd(
        &mut g,
        Command::Rotate {
            world: 1,
            pos: p + 1,
        },
    )?;
    cmd(&mut g, Command::Observe(None))?;
    g.advance(40);
    cmd(&mut g, Command::Observe(Some(1)))?;
    for _ in 0..3 {
        cmd(
            &mut g,
            Command::Rotate {
                world: 1,
                pos: p + 1,
            },
        )?;
    }
    cmd(&mut g, Command::Observe(None))?;
    continuation(&mut g, "specialist")?;
    if g.worlds[1].buildings[&(p + 2)].input.total()
        + g.worlds[1].buildings[&(p + 2)].output.total()
        == 0
    {
        return Err("Recovered specialist output did not reach Storage".into());
    }
    if g.worlds[0].produced.get(Resource::Alloy) != origin_start
        || g.worlds[1].produced.get(Resource::Alloy) <= foundry_start
    {
        return Err("Specialist did not move manufacturing to Foundry".into());
    }
    println!(
        "A / Industrial Specialist: passed. Foundry Alloy {}, imported Ferrite {}; Blueprint reuse/undo, route repair and save continuation passed.",
        g.worlds[1].produced.get(Resource::Alloy),
        g.worlds[1].stats.import_sources[0].get(Resource::Ferrite)
    );
    Ok(())
}
fn distributed(mut g: Game) -> Result<Game, String> {
    let source = 35 * SIZE + 28;
    let receiver = 30 * SIZE + 28;
    for (w, p, k) in [
        (0, source, Kind::Portal),
        (2, receiver, Kind::Portal),
        (2, receiver + 1, Kind::Assembler),
        (2, receiver + 2, Kind::Portal),
        (0, 29 * SIZE + 31, Kind::Storage),
    ] {
        funded_build(&mut g, w, p, k)?;
    }
    for p in [
        receiver - SIZE,
        receiver + 1 - SIZE,
        receiver + 2 - SIZE,
        receiver + 3 - SIZE,
    ] {
        funded_build(&mut g, 2, p, Kind::Solar)?;
    }
    configure(&mut g, 2, receiver + 1, |s| {
        s.recipe = Some("cryocircuits".into())
    })?;
    cmd(
        &mut g,
        Command::Link {
            world: 2,
            pos: receiver + 2,
            target_world: 0,
            target_pos: 29 * SIZE + 30,
        },
    )?;
    cmd(&mut g, Command::Observe(Some(0)))?;
    cmd(
        &mut g,
        Command::Link {
            world: 0,
            pos: source,
            target_world: 2,
            target_pos: receiver,
        },
    )?;
    for (r, n) in [(Resource::Crystal, 3), (Resource::Conductor, 6)] {
        ensure(&mut g, r, n)?;
        cmd(
            &mut g,
            Command::Load {
                world: 0,
                pos: source,
                resource: r,
            },
        )?;
    }
    cmd(&mut g, Command::Observe(None))?;
    g.advance(400);
    if g.worlds[2].produced.get(Resource::Circuit) < 3
        || g.worlds[0].stats.import_sources[2].get(Resource::Circuit) == 0
    {
        return Err("Distributed cryogenic chain stalled".into());
    }
    continuation(&mut g, "distributed")?;
    println!(
        "B / Distributed Industry: passed. Cryosphere Circuits {}, returned to Origin {}; four branches reached from starting cargo; save continuation passed.",
        g.worlds[2].produced.get(Resource::Circuit),
        g.worlds[0].stats.import_sources[2].get(Resource::Circuit)
    );
    Ok(g)
}
fn renewable(mut g: Game) -> Result<(), String> {
    let pole = 20 * SIZE + 40;
    for (p, k) in [
        (pole, Kind::PowerPole),
        (pole + 1, Kind::Solar),
        (pole + 2, Kind::Solar),
        (pole + SIZE, Kind::Battery),
        (pole + SIZE + 1, Kind::Furnace),
        (pole + 20, Kind::PowerPole),
        (pole + 21, Kind::Furnace),
    ] {
        funded_build(&mut g, 0, p, k)?;
    }
    cmd(
        &mut g,
        Command::GridMode {
            world: 0,
            local: true,
        },
    )?;
    ensure(&mut g, Resource::Ferrite, 20)?;
    cmd(
        &mut g,
        Command::Load {
            world: 0,
            pos: pole + SIZE + 1,
            resource: Resource::Ferrite,
        },
    )?;
    cmd(
        &mut g,
        Command::Load {
            world: 0,
            pos: pole + 21,
            resource: Resource::Ferrite,
        },
    )?;
    let carbon = g.worlds[0].stats.consumed.get(Resource::Carbon);
    cmd(&mut g, Command::Observe(None))?;
    g.advance(100);
    if g.worlds[0].buildings[&(pole + SIZE)].energy == 0
        || g.worlds[0].buildings[&(pole + 21)].status != Status::NoPower
    {
        return Err("Renewable grid isolation or charging failed".into());
    }
    for p in [pole + 1, pole + 2] {
        configure(&mut g, 0, p, |s| s.enabled = false)?;
    }
    ensure(&mut g, Resource::Ferrite, 10)?;
    cmd(
        &mut g,
        Command::Load {
            world: 0,
            pos: pole + SIZE + 1,
            resource: Resource::Ferrite,
        },
    )?;
    let stored = g.worlds[0].buildings[&(pole + SIZE)].energy;
    cmd(&mut g, Command::Observe(None))?;
    continuation(&mut g, "renewable")?;
    let after = g.worlds[0].buildings[&(pole + SIZE)].energy;
    if after >= stored || g.worlds[0].stats.consumed.get(Resource::Carbon) != carbon {
        return Err("Renewable battery discharge or fuel accounting failed".into());
    }
    println!(
        "C / Renewable Industry: passed. Stored energy {stored} -> {after} with Solar disabled; zero Carbon consumed; isolated consumer unpowered; save continuation passed."
    );
    Ok(())
}
pub(super) fn verify() -> Result<(), String> {
    let g = prepared()?;
    specialist(g.clone())?;
    distributed(g.clone())?;
    renewable(g)?;
    println!(
        "D / Temporal Factory: not implemented; thermal and local temporal engineering are deferred.\nThese command scenarios verify reachability and rules, not human enjoyment."
    );
    Ok(())
}
pub(super) fn render_fixture() -> Result<Game, String> {
    distributed(prepared()?)
}
pub(super) fn benchmark() -> Result<(), String> {
    let mut g = Game::laboratory(7421);
    for w in 0..4 {
        cmd(&mut g, Command::Observe(Some(w)))?;
        cmd(
            &mut g,
            Command::GridMode {
                world: w,
                local: true,
            },
        )?;
        for y in (0..SIZE).step_by(8) {
            for x in (0..SIZE).step_by(8) {
                let p = y * SIZE + x;
                let shapes = [
                    (p, Kind::PowerPole, 0),
                    (p + 1, Kind::Solar, 0),
                    (p + 3, Kind::Solar, 0),
                    (p + 2, Kind::Battery, 0),
                    (p + SIZE, Kind::Furnace, 0),
                    (p + SIZE + 1, Kind::LabSink, 0),
                    (p + SIZE * 2, Kind::LabSource, 3),
                ];
                if w == 3 && shapes.iter().any(|(p, _, _)| g.worlds[w].terrain[*p] == 3) {
                    continue;
                }
                for (pos, kind, dir) in shapes {
                    cmd(
                        &mut g,
                        Command::Build {
                            world: w,
                            pos,
                            kind,
                            dir,
                        },
                    )?;
                }
            }
        }
    }
    cmd(&mut g, Command::Observe(None))?;
    g.advance(100);
    let count: usize = g.worlds.iter().map(|w| w.buildings.len()).sum();
    let networks: usize = g.worlds.iter().map(|w| w.power.networks.len()).sum();
    let rebuilds: u64 = g.worlds.iter().map(|w| w.power.rebuilds).sum();
    let now = std::time::Instant::now();
    g.advance(2000);
    let elapsed = now.elapsed().as_secs_f64();
    let after: u64 = g.worlds.iter().map(|w| w.power.rebuilds).sum();
    if after != rebuilds {
        return Err("Power topology rebuilt without layout changes".into());
    }
    g.validate()?;
    println!(
        "Engineering Lab workload / {count} structures / 4 worlds / {networks} independent grids / 2000 measured ticks\nElapsed: {elapsed:.3} s\nMean tick: {:.3} ms\nAdditional topology rebuilds: {}\nIncludes live Sources, Sinks, Furnaces, Solar, Batteries, statistics and backpressure. This is an artificial stress fixture.",
        elapsed * 1000. / 2000.,
        after - rebuilds
    );
    Ok(())
}
