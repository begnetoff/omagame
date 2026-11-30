use absence::{sim::*, statistics::HISTORY_LIMIT, technology::Branch, worldgen::WorldType};
fn build(g: &mut Game, w: usize, p: usize, k: Kind) {
    g.command(Command::Observe(Some(w))).unwrap();
    g.command(Command::Build {
        world: w,
        pos: p,
        kind: k,
        dir: 0,
    })
    .unwrap();
}
#[test]
fn discovery_branches_open_worlds_independently_and_keep_first_signal() {
    let mut g = Game::new(7);
    g.electronics = true;
    g.portals = true;
    g.delivered = 40;
    for w in g.worlds.iter_mut().take(2) {
        w.produced.add(Resource::Alloy, 5);
    }
    assert!(g.objective_complete());
    assert!(g.command(Command::Observe(Some(3))).is_err());
    g.command(Command::Discover(Branch::Exploration)).unwrap();
    assert!(g.worlds[3].unlocked);
    assert!(!g.worlds[2].unlocked);
    assert!(g.objective_complete());
    g.worlds[0].produced.add(Resource::Circuit, 12);
    g.command(Command::Discover(Branch::Precision)).unwrap();
    assert!(g.worlds[2].unlocked);
    assert!(g.objective_complete());
}
#[test]
fn every_open_world_freezes_without_hidden_statistics_updates() {
    let mut g = Game::new(7);
    for w in &mut g.worlds {
        w.unlocked = true;
    }
    for observed in 0..4 {
        g.observed = Some(observed);
        let before = g.worlds[observed].clone();
        g.advance(150);
        assert_eq!(before, g.worlds[observed]);
    }
    assert_eq!(g.worlds[2].profile.kind, WorldType::Cryosphere);
    assert!(g.worlds[3].terrain.iter().filter(|&&t| t == 3).count() > 100);
}
#[test]
fn statistics_record_real_recipe_fuel_and_power_consumption() {
    let mut g = Game::new(7);
    build(&mut g, 0, 100, Kind::Generator);
    g.command(Command::Load {
        world: 0,
        pos: 100,
        resource: Resource::Carbon,
    })
    .unwrap();
    build(&mut g, 0, 101, Kind::Furnace);
    g.worlds[0]
        .buildings
        .get_mut(&101)
        .unwrap()
        .input
        .add(Resource::Ferrite, 20);
    g.observed = Some(1);
    g.advance(40);
    let report = g.flow_report(Some(0), 600);
    assert_eq!(report.produced.get(Resource::Alloy), 2);
    assert_eq!(report.consumed.get(Resource::Ferrite), 4);
    assert_eq!(report.consumed.get(Resource::Carbon), 1);
    assert_eq!(report.used, 160);
    assert_eq!(report.elapsed, 40);
    assert_eq!(g.worlds[0].buildings[&101].worked, 40);
}
#[test]
fn history_is_bounded_and_locked_worlds_do_not_simulate() {
    let mut g = Game::new(9);
    g.observed = None;
    g.advance(40000);
    assert_eq!(g.worlds[0].stats.history.len(), HISTORY_LIMIT);
    assert_eq!(g.worlds[1].stats.history.len(), HISTORY_LIMIT);
    assert_eq!(g.worlds[2].ticks, 0);
    assert!(g.worlds[2].stats.history.is_empty());
}
#[test]
fn cryosphere_has_real_precision_advantage_and_smelting_penalty() {
    let mut g = Game::new(7);
    g.portals = true;
    g.electronics = true;
    g.worlds[0].produced.add(Resource::Circuit, 12);
    g.command(Command::Discover(Branch::Precision)).unwrap();
    build(&mut g, 2, 100, Kind::Generator);
    g.command(Command::Load {
        world: 2,
        pos: 100,
        resource: Resource::Carbon,
    })
    .unwrap();
    build(&mut g, 2, 101, Kind::Furnace);
    g.worlds[2]
        .buildings
        .get_mut(&101)
        .unwrap()
        .input
        .add(Resource::Ferrite, 10);
    g.observed = Some(0);
    g.advance(40);
    assert_eq!(g.worlds[2].produced.get(Resource::Alloy), 1);
    let recipe = g
        .recipes
        .iter()
        .position(|r| r.id == "cryocircuits")
        .unwrap();
    build(&mut g, 0, 100, Kind::Assembler);
    assert!(
        g.command(Command::Recipe {
            world: 0,
            pos: 100,
            recipe
        })
        .is_err()
    );
}
