use absence::{blueprint::Settings, sim::*};
fn build(g: &mut Game, p: usize, k: Kind, d: u8) {
    g.research.logistics = true;
    g.command(Command::Build {
        world: 0,
        pos: p,
        kind: k,
        dir: d,
    })
    .unwrap();
}
#[test]
fn underground_crossing_preserves_stock_and_has_finite_capacity() {
    let mut g = Game::new(7);
    build(&mut g, 100, Kind::UndergroundIn, 0);
    build(&mut g, 105, Kind::UndergroundOut, 0);
    build(&mut g, 102, Kind::Conveyor, 1);
    g.worlds[0]
        .buildings
        .get_mut(&100)
        .unwrap()
        .input
        .add(Resource::Ferrite, 8);
    let n = g.total_items();
    g.observed = Some(1);
    g.advance(60);
    assert_eq!(g.total_items(), n);
    let exit = &g.worlds[0].buildings[&105];
    assert_eq!(exit.input.total() + exit.output.total(), 8);
    assert_eq!(
        g.worlds[0].buildings[&102].input.total() + g.worlds[0].buildings[&102].output.total(),
        0
    );
}
#[test]
fn underground_range_and_direction_are_enforced() {
    let mut g = Game::new(7);
    build(&mut g, 100, Kind::UndergroundIn, 0);
    build(&mut g, 107, Kind::UndergroundOut, 0);
    g.worlds[0]
        .buildings
        .get_mut(&100)
        .unwrap()
        .input
        .add(Resource::Ferrite, 8);
    g.observed = Some(1);
    g.advance(100);
    assert_eq!(
        g.worlds[0].buildings[&107].input.total() + g.worlds[0].buildings[&107].output.total(),
        0
    );
    assert_eq!(g.worlds[0].buildings[&100].output.total(), 8);
}
#[test]
fn prioritized_splitter_overflows_after_primary_fills() {
    let mut g = Game::new(7);
    for (p, k, d) in [
        (100, Kind::Splitter, 0),
        (101, Kind::Conveyor, 0),
        (164, Kind::Storage, 1),
    ] {
        build(&mut g, p, k, d);
    }
    g.command(Command::Configure {
        world: 0,
        pos: 100,
        settings: Settings {
            routing: 1,
            ..Default::default()
        },
    })
    .unwrap();
    g.worlds[0]
        .buildings
        .get_mut(&100)
        .unwrap()
        .input
        .add(Resource::Carbon, 4);
    g.observed = Some(1);
    let n = g.total_items();
    g.advance(40);
    assert_eq!(
        g.worlds[0].buildings[&101].input.total() + g.worlds[0].buildings[&101].output.total(),
        2
    );
    assert_eq!(
        g.worlds[0].buildings[&164].input.total() + g.worlds[0].buildings[&164].output.total(),
        2
    );
    assert_eq!(g.total_items(), n);
}
#[test]
fn disabling_storage_freezes_its_buffers_and_prevents_receiving() {
    let mut g = Game::new(7);
    build(&mut g, 100, Kind::Storage, 0);
    build(&mut g, 101, Kind::Storage, 0);
    g.worlds[0]
        .buildings
        .get_mut(&100)
        .unwrap()
        .input
        .add(Resource::Carbon, 5);
    g.command(Command::Configure {
        world: 0,
        pos: 100,
        settings: Settings {
            enabled: false,
            ..Default::default()
        },
    })
    .unwrap();
    let input = g.worlds[0].buildings[&100].input.clone();
    g.observed = Some(1);
    g.advance(40);
    assert_eq!(g.worlds[0].buildings[&100].input, input);
    assert_eq!(g.worlds[0].buildings[&101].input.total(), 0);
}
#[test]
fn reflected_splitter_preserves_reflected_secondary_connection() {
    let mut g = Game::new(7);
    build(&mut g, 100, Kind::Splitter, 2);
    build(&mut g, 164, Kind::Storage, 0);
    g.command(Command::Configure {
        world: 0,
        pos: 100,
        settings: Settings {
            filter: Some(Resource::Ferrite),
            mirrored: true,
            ..Default::default()
        },
    })
    .unwrap();
    g.worlds[0]
        .buildings
        .get_mut(&100)
        .unwrap()
        .input
        .add(Resource::Silicate, 4);
    g.observed = None;
    g.advance(40);
    assert_eq!(
        g.worlds[0].buildings[&164].output.get(Resource::Silicate),
        4
    );
}
#[test]
fn loaded_tunnel_survives_save_and_dismantling_without_loss() {
    let mut g = Game::new(7);
    build(&mut g, 100, Kind::UndergroundIn, 0);
    build(&mut g, 105, Kind::UndergroundOut, 0);
    g.command(Command::Load {
        world: 0,
        pos: 100,
        resource: Resource::Carbon,
    })
    .unwrap();
    g.observed = Some(1);
    g.advance(15);
    let path = std::env::temp_dir().join(format!("absence-tunnel-{}.json", std::process::id()));
    absence::save::save(&g, &path).unwrap();
    let (mut loaded, _) = absence::save::load(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    assert_eq!(g.total_items(), loaded.total_items());
    loaded.observed = Some(0);
    let n = loaded.cargo.get(Resource::Carbon) + loaded.worlds[0].stock().get(Resource::Carbon);
    loaded
        .command(Command::DemolishArea {
            world: 0,
            positions: vec![100, 105],
        })
        .unwrap();
    assert_eq!(loaded.cargo.get(Resource::Carbon), n);
}
