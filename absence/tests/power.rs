use absence::{blueprint::Settings, sim::*};
fn build(g: &mut Game, x: usize, y: usize, k: Kind) {
    g.command(Command::Build {
        world: 0,
        pos: y * SIZE + x,
        kind: k,
        dir: 0,
    })
    .unwrap();
}
fn base() -> Game {
    let mut g = Game::new(2);
    g.electronics = true;
    g.research.power = true;
    g.worlds[0].profile.solar = 4;
    g
}
#[test]
fn isolated_grids_do_not_share_power() {
    let mut g = base();
    for (x, y, k) in [
        (10, 10, Kind::PowerPole),
        (11, 10, Kind::Solar),
        (12, 10, Kind::Furnace),
        (30, 10, Kind::PowerPole),
        (31, 10, Kind::Furnace),
    ] {
        build(&mut g, x, y, k);
    }
    g.worlds[0]
        .buildings
        .get_mut(&(10 * SIZE + 12))
        .unwrap()
        .input
        .add(Resource::Ferrite, 4);
    g.worlds[0]
        .buildings
        .get_mut(&(10 * SIZE + 31))
        .unwrap()
        .input
        .add(Resource::Ferrite, 4);
    g.command(Command::GridMode {
        world: 0,
        local: true,
    })
    .unwrap();
    g.observed = Some(1);
    g.advance(20);
    assert_eq!(g.worlds[0].power.networks.len(), 2);
    assert_eq!(
        g.worlds[0].buildings[&(10 * SIZE + 12)]
            .output
            .get(Resource::Alloy),
        1
    );
    assert_eq!(
        g.worlds[0].buildings[&(10 * SIZE + 31)].status,
        Status::NoPower
    );
    let rebuilds = g.worlds[0].power.rebuilds;
    g.advance(50);
    assert_eq!(g.worlds[0].power.rebuilds, rebuilds);
}
#[test]
fn switches_merge_and_split_and_priorities_are_deterministic() {
    let mut g = base();
    for (x, y, k) in [
        (10, 10, Kind::PowerPole),
        (9, 10, Kind::Solar),
        (11, 10, Kind::Furnace),
        (22, 10, Kind::PowerPole),
        (23, 10, Kind::Furnace),
        (16, 10, Kind::PowerSwitch),
    ] {
        build(&mut g, x, y, k);
    }
    for x in [11, 23] {
        g.worlds[0]
            .buildings
            .get_mut(&(10 * SIZE + x))
            .unwrap()
            .input
            .add(Resource::Ferrite, 10);
    }
    g.command(Command::Configure {
        world: 0,
        pos: 10 * SIZE + 23,
        settings: Settings {
            recipe: Some("alloy".into()),
            priority: 2,
            ..Default::default()
        },
    })
    .unwrap();
    g.command(Command::GridMode {
        world: 0,
        local: true,
    })
    .unwrap();
    g.observed = Some(1);
    g.advance(20);
    assert_eq!(g.worlds[0].power.networks.len(), 1);
    assert_eq!(
        g.worlds[0].buildings[&(10 * SIZE + 23)]
            .output
            .get(Resource::Alloy),
        1
    );
    assert_eq!(g.worlds[0].buildings[&(10 * SIZE + 11)].output.total(), 0);
    g.observed = Some(0);
    g.command(Command::Configure {
        world: 0,
        pos: 10 * SIZE + 16,
        settings: Settings {
            enabled: false,
            ..Default::default()
        },
    })
    .unwrap();
    g.observed = Some(1);
    g.advance(20);
    assert_eq!(g.worlds[0].power.networks.len(), 2);
    assert_eq!(
        g.worlds[0].buildings[&(10 * SIZE + 23)].status,
        Status::NoPower
    );
    assert_eq!(
        g.worlds[0].buildings[&(10 * SIZE + 11)]
            .output
            .get(Resource::Alloy),
        1
    );
}
#[test]
fn batteries_store_surplus_and_only_release_real_energy() {
    let mut g = base();
    build(&mut g, 10, 10, Kind::Solar);
    build(&mut g, 11, 10, Kind::Battery);
    g.observed = Some(1);
    g.advance(50);
    assert_eq!(g.worlds[0].buildings[&(10 * SIZE + 11)].energy, 200);
    g.observed = Some(0);
    g.command(Command::Configure {
        world: 0,
        pos: 10 * SIZE + 10,
        settings: Settings {
            enabled: false,
            ..Default::default()
        },
    })
    .unwrap();
    build(&mut g, 12, 10, Kind::Furnace);
    g.worlds[0]
        .buildings
        .get_mut(&(10 * SIZE + 12))
        .unwrap()
        .input
        .add(Resource::Ferrite, 10);
    g.observed = Some(1);
    g.advance(100);
    assert_eq!(g.worlds[0].stats.energy_used, 200);
    assert_eq!(g.worlds[0].buildings[&(10 * SIZE + 11)].energy, 0);
    assert_eq!(
        g.worlds[0].buildings[&(10 * SIZE + 12)]
            .output
            .get(Resource::Alloy),
        2
    );
    g.advance(100);
    assert_eq!(g.worlds[0].stats.energy_used, 200);
    assert_eq!(
        g.worlds[0].buildings[&(10 * SIZE + 12)].status,
        Status::NoPower
    );
}
#[test]
fn fuel_charging_and_save_resume_cannot_create_energy() {
    let mut g = base();
    build(&mut g, 10, 10, Kind::Generator);
    build(&mut g, 11, 10, Kind::Battery);
    g.command(Command::Load {
        world: 0,
        pos: 10 * SIZE + 10,
        resource: Resource::Carbon,
    })
    .unwrap();
    g.command(Command::Configure {
        world: 0,
        pos: 10 * SIZE + 11,
        settings: Settings {
            routing: 1,
            ..Default::default()
        },
    })
    .unwrap();
    g.observed = Some(1);
    g.advance(50);
    assert_eq!(g.worlds[0].buildings[&(10 * SIZE + 11)].energy, 500);
    assert_eq!(g.worlds[0].stats.energy_generated, 500);
    assert_eq!(g.worlds[0].buildings[&(10 * SIZE + 10)].fuel, 1500);
    let path = std::env::temp_dir().join(format!("absence-battery-{}.json", std::process::id()));
    absence::save::save(&g, &path).unwrap();
    let (mut loaded, _) = absence::save::load(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    g.advance(100);
    loaded.advance(100);
    assert_eq!(
        serde_json::to_string(&g).unwrap(),
        serde_json::to_string(&loaded).unwrap()
    );
    assert_eq!(g.worlds[0].buildings[&(10 * SIZE + 11)].energy, 1000);
    assert_eq!(g.worlds[0].stats.energy_generated, 1000);
    assert_eq!(g.worlds[0].buildings[&(10 * SIZE + 10)].fuel, 1000);
}
