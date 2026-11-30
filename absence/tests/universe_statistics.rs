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
#[test]
fn migrated_totals_are_not_reported_as_recent_production_without_history() {
    let mut g = Game::new(9);
    g.ticks = 1000;
    g.worlds[0].ticks = 900;
    g.worlds[0].produced.add(Resource::Alloy, 40);
    assert_eq!(g.flow_report(Some(0), 600).produced.get(Resource::Alloy), 0);
    assert_eq!(g.flow_report(Some(0), 0).produced.get(Resource::Alloy), 40);
    let frozen = g.worlds[0].clone();
    g.advance(100);
    assert_eq!(g.worlds[0], frozen);
    assert_eq!(g.flow_report(Some(0), 600).produced.get(Resource::Alloy), 0);
}
#[test]
fn expanded_maps_keep_required_deposits_and_clear_starter_land_across_seeds() {
    for seed in 0..64 {
        let g = Game::new(seed);
        for w in &g.worlds {
            assert!(
                w.deposits[29 * SIZE + 26]
                    .as_ref()
                    .is_some_and(|d| d.resource == Resource::Ferrite && d.amount >= 400)
            );
            for r in [
                Resource::Ferrite,
                Resource::Silicate,
                Resource::Carbon,
                Resource::Crystal,
            ] {
                assert!(
                    w.deposits
                        .iter()
                        .flatten()
                        .any(|d| d.resource == r && d.amount > 0)
                );
            }
            assert_eq!(w.landmarks.len(), 7);
        }
        assert!(
            g.worlds[2]
                .landmarks
                .iter()
                .filter(|p| p.resource == Resource::Crystal)
                .count()
                >= 2
        );
        assert!(
            g.worlds[3]
                .landmarks
                .iter()
                .filter(|p| p.resource == Resource::Crystal)
                .count()
                >= 2
        );
        assert_ne!(g.worlds[3].terrain[29 * SIZE + 26], 3);
    }
}
#[test]
fn fracture_cadence_reserves_finite_stock_and_recipe_pays_real_power() {
    let mut g = Game::laboratory(7);
    let tiles: Vec<usize> = (0..SIZE * SIZE)
        .filter(|p| g.worlds[3].terrain[*p] != 3)
        .take(3)
        .collect();
    let portal = tiles[0];
    let generator = tiles[1];
    let assembler = tiles[2];
    build(&mut g, 0, 100, Kind::Portal);
    build(&mut g, 3, portal, Kind::Portal);
    build(&mut g, 3, generator, Kind::Generator);
    g.command(Command::Load {
        world: 3,
        pos: generator,
        resource: Resource::Carbon,
    })
    .unwrap();
    g.command(Command::Load {
        world: 3,
        pos: portal,
        resource: Resource::Ferrite,
    })
    .unwrap();
    g.command(Command::Link {
        world: 3,
        pos: portal,
        target_world: 0,
        target_pos: 100,
    })
    .unwrap();
    g.observed = Some(0);
    g.advance(20);
    assert_eq!(g.shipments.len(), 4);
    assert_eq!(g.worlds[0].buildings[&100].output.total(), 0);
    g.observed = Some(3);
    let frozen = g.worlds[3].clone();
    g.advance(20);
    assert_eq!(g.worlds[3], frozen);
    assert_eq!(
        g.worlds[0].stats.import_sources[3].get(Resource::Ferrite),
        4
    );
    build(&mut g, 3, assembler, Kind::Assembler);
    let recipe = g
        .recipes
        .iter()
        .position(|r| r.id == "resonant_circuits")
        .unwrap();
    g.command(Command::Recipe {
        world: 3,
        pos: assembler,
        recipe,
    })
    .unwrap();
    for resource in [Resource::Crystal, Resource::Silicate] {
        g.command(Command::Load {
            world: 3,
            pos: assembler,
            resource,
        })
        .unwrap();
    }
    g.observed = Some(0);
    g.advance(30);
    assert_eq!(g.worlds[3].produced.get(Resource::Circuit), 2);
    assert_eq!(
        g.worlds[3].stats.production_energy[Resource::Circuit as usize],
        300
    );
}
