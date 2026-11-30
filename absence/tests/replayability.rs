use absence::{campaign, content, save, sim::*};
fn build(g: &mut Game, w: usize, p: usize, kind: Kind, dir: u8) {
    g.command(Command::Observe(Some(w))).unwrap();
    g.command(Command::Build {
        world: w,
        pos: p,
        kind,
        dir,
    })
    .unwrap();
}
#[test]
fn solar_replaces_fuel_and_never_runs_while_observed() {
    let mut g = Game::new(42);
    g.electronics = true;
    build(&mut g, 0, 100, Kind::Solar, 0);
    build(&mut g, 0, 102, Kind::Solar, 0);
    build(&mut g, 0, 103, Kind::Generator, 0);
    build(&mut g, 0, 101, Kind::Furnace, 0);
    g.command(Command::Load {
        world: 0,
        pos: 103,
        resource: Resource::Carbon,
    })
    .unwrap();
    g.worlds[0]
        .buildings
        .get_mut(&101)
        .unwrap()
        .input
        .add(Resource::Ferrite, 10);
    let before = g.worlds[0].clone();
    g.advance(100);
    assert_eq!(before, g.worlds[0]);
    g.observed = Some(1);
    g.advance(100);
    assert_eq!(g.worlds[0].buildings[&101].output.get(Resource::Alloy), 5);
    assert_eq!(g.worlds[0].buildings[&103].input.get(Resource::Carbon), 10);
    assert_eq!(g.worlds[0].buildings[&103].fuel, 0);
}
#[test]
fn solar_research_gate_is_atomic() {
    let mut g = Game::new(3);
    let before = serde_json::to_string(&g).unwrap();
    assert!(
        g.command(Command::Build {
            world: 0,
            pos: 100,
            kind: Kind::Solar,
            dir: 0
        })
        .is_err()
    );
    assert_eq!(before, serde_json::to_string(&g).unwrap());
}
#[test]
fn splitters_balance_and_conserve_materials() {
    let mut g = Game::new(9);
    build(&mut g, 0, 100, Kind::Splitter, 0);
    build(&mut g, 0, 101, Kind::Storage, 0);
    build(&mut g, 0, 164, Kind::Storage, 1);
    g.worlds[0]
        .buildings
        .get_mut(&100)
        .unwrap()
        .input
        .add(Resource::Ferrite, 4);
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
fn filtered_splitters_route_without_leaking_to_wrong_output() {
    let mut g = Game::new(9);
    build(&mut g, 0, 100, Kind::Splitter, 0);
    build(&mut g, 0, 101, Kind::Storage, 0);
    build(&mut g, 0, 164, Kind::Storage, 1);
    g.command(Command::Filter {
        world: 0,
        pos: 100,
        resource: Some(Resource::Ferrite),
    })
    .unwrap();
    let b = g.worlds[0].buildings.get_mut(&100).unwrap();
    b.input.add(Resource::Ferrite, 2);
    b.input.add(Resource::Silicate, 2);
    g.observed = None;
    let n = g.total_items();
    g.advance(40);
    let forward = &g.worlds[0].buildings[&101];
    let right = &g.worlds[0].buildings[&164];
    assert_eq!(
        forward.input.get(Resource::Ferrite) + forward.output.get(Resource::Ferrite),
        2
    );
    assert_eq!(
        right.input.get(Resource::Silicate) + right.output.get(Resource::Silicate),
        2
    );
    assert_eq!(g.total_items(), n);
}
#[test]
fn splitter_falls_back_when_preferred_destination_is_blocked() {
    let mut g = Game::new(8);
    build(&mut g, 0, 100, Kind::Splitter, 0);
    build(&mut g, 0, 164, Kind::Storage, 1);
    g.worlds[0]
        .buildings
        .get_mut(&100)
        .unwrap()
        .input
        .add(Resource::Ferrite, 4);
    g.observed = None;
    let n = g.total_items();
    g.advance(40);
    assert_eq!(
        g.worlds[0].buildings[&100].input.total() + g.worlds[0].buildings[&100].output.total(),
        0
    );
    assert_eq!(g.total_items(), n);
}
#[test]
fn alternative_recipes_consume_inputs_and_backpressure_preserves_them() {
    let mut g = Game::new(4);
    g.electronics = true;
    build(&mut g, 0, 100, Kind::Generator, 0);
    build(&mut g, 0, 101, Kind::Furnace, 0);
    g.command(Command::Load {
        world: 0,
        pos: 100,
        resource: Resource::Carbon,
    })
    .unwrap();
    let recipe = g
        .recipes
        .iter()
        .position(|r| r.id == "carbothermal")
        .unwrap();
    g.command(Command::Recipe {
        world: 0,
        pos: 101,
        recipe,
    })
    .unwrap();
    let b = g.worlds[0].buildings.get_mut(&101).unwrap();
    b.input.add(Resource::Ferrite, 4);
    b.input.add(Resource::Carbon, 2);
    g.observed = Some(1);
    g.advance(32);
    let b = &g.worlds[0].buildings[&101];
    assert_eq!(b.output.get(Resource::Alloy), 4);
    assert_eq!(b.input.total(), 0);
    let b = g.worlds[0].buildings.get_mut(&101).unwrap();
    b.input.add(Resource::Ferrite, 2);
    b.input.add(Resource::Carbon, 1);
    b.output.add(Resource::Alloy, 20);
    g.advance(100);
    assert_eq!(g.worlds[0].buildings[&101].input.total(), 3);
}
#[test]
fn seed_changes_geography_conditions_and_contracts_without_softlocks() {
    let mut fingerprints = std::collections::BTreeSet::new();
    let mut profiles = std::collections::BTreeSet::new();
    let mut commissions = std::collections::BTreeSet::new();
    for seed in 0..200 {
        let g = Game::new(seed);
        g.validate().unwrap();
        for w in &g.worlds {
            assert_eq!(w.landmarks.len(), 7);
            assert!(
                w.deposits[29 * SIZE + 26]
                    .as_ref()
                    .is_some_and(|d| d.resource == Resource::Ferrite && d.amount >= 400)
            );
            for r in [
                Resource::Ferrite,
                Resource::Carbon,
                Resource::Silicate,
                Resource::Crystal,
            ] {
                assert!(
                    w.deposits
                        .iter()
                        .flatten()
                        .any(|d| d.resource == r && d.amount > 0)
                );
            }
        }
        fingerprints.insert(serde_json::to_string(&g.worlds[0].landmarks).unwrap());
        profiles.insert(g.worlds[1].profile.name.clone());
        commissions.insert(serde_json::to_string(&g.contracts).unwrap());
        assert_eq!(Game::new(seed).worlds, g.worlds);
    }
    assert!(fingerprints.len() > 190);
    assert_eq!(profiles.len(), 4);
    assert!(commissions.len() > 190);
}
fn commissioned_game() -> Game {
    let mut g = Game::new(43);
    g.portals = true;
    g.delivered = 20;
    for w in &mut g.worlds {
        w.produced.add(Resource::Alloy, 5);
    }
    g
}
#[test]
fn commissions_consume_stock_once_and_only_in_the_requested_world() {
    let mut g = commissioned_game();
    let c = g.contracts[0].clone();
    build(&mut g, c.world, 100, Kind::Storage, 0);
    g.worlds[c.world]
        .buildings
        .get_mut(&100)
        .unwrap()
        .input
        .add(c.resource, c.amount);
    let n = g.total_items();
    g.command(Command::Consign {
        world: c.world,
        pos: 100,
        contract: 0,
    })
    .unwrap();
    assert!(g.contracts[0].complete());
    assert_eq!(g.total_items(), n - c.amount as u64);
    let before = serde_json::to_string(&g).unwrap();
    assert!(
        g.command(Command::Consign {
            world: c.world,
            pos: 100,
            contract: 0
        })
        .is_err()
    );
    assert_eq!(before, serde_json::to_string(&g).unwrap());
}
#[test]
fn commissions_support_partial_batches_and_surveys_do_not_create_items() {
    let mut g = commissioned_game();
    assert!(g.command(Command::NextSurvey).is_err());
    for i in 0..3 {
        let c = g.contracts[i].clone();
        build(&mut g, c.world, 100 + i, Kind::Storage, 0);
        for n in [3, c.amount - 3] {
            g.worlds[c.world]
                .buildings
                .get_mut(&(100 + i))
                .unwrap()
                .input
                .add(c.resource, n);
            g.command(Command::Consign {
                world: c.world,
                pos: 100 + i,
                contract: i,
            })
            .unwrap();
        }
        assert!(g.contracts[i].complete());
    }
    let n = g.total_items();
    g.command(Command::NextSurvey).unwrap();
    assert_eq!(g.survey, 1);
    assert_eq!(g.total_items(), n);
    assert_eq!(g.contracts, campaign::contracts(g.seed, 1));
    assert!(g.contracts.iter().all(|c| c.supplied == 0));
}
#[test]
fn failed_consignments_are_atomic() {
    let mut g = commissioned_game();
    let w = 1 - g.contracts[0].world;
    build(&mut g, w, 100, Kind::Storage, 0);
    let before = serde_json::to_string(&g).unwrap();
    assert!(
        g.command(Command::Consign {
            world: w,
            pos: 100,
            contract: 0
        })
        .is_err()
    );
    assert_eq!(before, serde_json::to_string(&g).unwrap());
}
#[test]
fn starting_recipes_use_stable_ids_instead_of_array_positions() {
    let mut g = Game::new(1);
    g.recipes.swap(0, 4);
    build(&mut g, 0, 100, Kind::Furnace, 0);
    assert_eq!(g.recipes[g.worlds[0].buildings[&100].recipe].id, "alloy");
    let mut recipes = content::builtin();
    recipes[0].machine = Kind::Assembler;
    assert!(content::parse(&serde_json::to_string(&recipes).unwrap()).is_err());
}
#[test]
fn legacy_v1_save_migrates_without_replacing_existing_factory_state() {
    let mut g = Game::new(8);
    build(&mut g, 1, 100, Kind::Generator, 0);
    g.command(Command::Load {
        world: 1,
        pos: 100,
        resource: Resource::Carbon,
    })
    .unwrap();
    let mut payload = serde_json::to_value(&g).unwrap();
    let object = payload.as_object_mut().unwrap();
    object.remove("contracts");
    object.remove("survey");
    object["recipes"].as_array_mut().unwrap().truncate(3);
    for w in object.get_mut("worlds").unwrap().as_array_mut().unwrap() {
        let w = w.as_object_mut().unwrap();
        w.remove("profile");
        w.remove("landmarks");
        for b in w
            .get_mut("buildings")
            .unwrap()
            .as_object_mut()
            .unwrap()
            .values_mut()
        {
            b.as_object_mut().unwrap().remove("route");
        }
    }
    let payload = serde_json::to_string(&payload).unwrap();
    let mut hash = 0xcbf29ce484222325u64;
    for b in payload.bytes() {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    let envelope =
        serde_json::json!({"version":1,"checksum":format!("{hash:016x}"),"payload":payload});
    let loaded = save::decode(&serde_json::to_vec(&envelope).unwrap()).unwrap();
    assert_eq!(
        loaded.worlds[1].buildings[&100].input.get(Resource::Carbon),
        10
    );
    assert_eq!(loaded.worlds[1].profile.smelting, 2);
    assert_eq!(loaded.contracts.len(), 3);
    assert!(loaded.recipes.iter().any(|r| r.id == "crystal_circuits"));
    loaded.validate().unwrap();
}
#[test]
fn new_profiles_routes_and_partial_commissions_survive_save_and_resume() {
    let mut g = commissioned_game();
    g.electronics = true;
    let c = g.contracts[0].clone();
    build(&mut g, c.world, 100, Kind::Storage, 0);
    g.worlds[c.world]
        .buildings
        .get_mut(&100)
        .unwrap()
        .input
        .add(c.resource, 3);
    g.command(Command::Consign {
        world: c.world,
        pos: 100,
        contract: 0,
    })
    .unwrap();
    build(&mut g, 0, 200, Kind::Solar, 0);
    build(&mut g, 0, 201, Kind::Splitter, 1);
    g.worlds[0].buildings.get_mut(&201).unwrap().route = 1;
    let path = std::env::temp_dir().join(format!("absence-v2-{}.json", std::process::id()));
    save::save(&g, &path).unwrap();
    let (mut loaded, _) = save::load(&path).unwrap();
    assert_eq!(loaded.contracts[0].supplied, 3);
    assert_eq!(loaded.worlds[0].buildings[&201].route, 1);
    assert_eq!(loaded.worlds[1].profile, g.worlds[1].profile);
    g.observed = None;
    loaded.observed = None;
    g.advance(200);
    loaded.advance(200);
    assert_eq!(
        serde_json::to_string(&g).unwrap(),
        serde_json::to_string(&loaded).unwrap()
    );
    let _ = std::fs::remove_file(path);
}
#[test]
fn portal_latency_follows_sending_world_conditions() {
    let mut g = Game::new(1);
    g.portals = true;
    build(&mut g, 1, 100, Kind::Generator, 0);
    g.command(Command::Load {
        world: 1,
        pos: 100,
        resource: Resource::Carbon,
    })
    .unwrap();
    build(&mut g, 1, 101, Kind::Portal, 0);
    build(&mut g, 0, 101, Kind::Portal, 0);
    g.observed = Some(1);
    g.command(Command::Link {
        world: 1,
        pos: 101,
        target_world: 0,
        target_pos: 101,
    })
    .unwrap();
    g.worlds[1]
        .buildings
        .get_mut(&101)
        .unwrap()
        .input
        .add(Resource::Ferrite, 1);
    g.observed = Some(0);
    g.advance(10);
    assert_eq!(
        g.shipments[0].ready,
        10 + g.worlds[1].profile.transit_ticks as u64
    );
    let frozen = g.worlds[0].clone();
    g.advance(40);
    assert_eq!(frozen, g.worlds[0]);
    g.observed = Some(1);
    g.tick();
    assert_eq!(g.delivered, 1);
}
#[test]
fn input_reservations_leave_room_for_every_recipe_ingredient() {
    let mut g = Game::new(3);
    build(&mut g, 0, 100, Kind::Assembler, 0);
    g.cargo.add(Resource::Silicate, 20);
    g.command(Command::Load {
        world: 0,
        pos: 100,
        resource: Resource::Silicate,
    })
    .unwrap();
    g.command(Command::Load {
        world: 0,
        pos: 100,
        resource: Resource::Silicate,
    })
    .unwrap();
    let b = &g.worlds[0].buildings[&100];
    assert_eq!(b.input.get(Resource::Silicate), 12);
    assert_eq!(b.input_room_for(Resource::Alloy, &g.recipes), 12);
    assert!(
        g.command(Command::Load {
            world: 0,
            pos: 100,
            resource: Resource::Silicate
        })
        .is_err()
    );
    g.command(Command::Load {
        world: 0,
        pos: 100,
        resource: Resource::Alloy,
    })
    .unwrap();
    assert_eq!(g.worlds[0].buildings[&100].input.get(Resource::Alloy), 10);
}
#[test]
fn mixed_buffers_keep_producing_despite_oversupplied_ingredient() {
    let mut g = Game::new(9);
    build(&mut g, 0, 100, Kind::Generator, 0);
    g.command(Command::Load {
        world: 0,
        pos: 100,
        resource: Resource::Carbon,
    })
    .unwrap();
    build(&mut g, 0, 101, Kind::Assembler, 1);
    build(&mut g, 0, 102, Kind::Storage, 2);
    build(&mut g, 0, 165, Kind::Storage, 1);
    let source = g.worlds[0].buildings.get_mut(&102).unwrap();
    source.input.add(Resource::Silicate, 50);
    source.input.add(Resource::Alloy, 30);
    g.observed = Some(1);
    g.advance(1000);
    assert_eq!(g.worlds[0].produced.get(Resource::Conductor), 60);
    let target = &g.worlds[0].buildings[&165];
    assert_eq!(
        target.input.get(Resource::Conductor) + target.output.get(Resource::Conductor),
        60
    );
}
