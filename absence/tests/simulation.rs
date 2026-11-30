use absence::{content, save, sim::*};
fn build(g: &mut Game, w: usize, p: usize, k: Kind, d: u8) {
    g.command(Command::Observe(Some(w))).unwrap();
    g.command(Command::Build {
        world: w,
        pos: p,
        kind: k,
        dir: d,
    })
    .unwrap();
}
fn powered_furnace() -> Game {
    let mut g = Game::new(42);
    build(&mut g, 0, 100, Kind::Generator, 0);
    g.command(Command::Load {
        world: 0,
        pos: 100,
        resource: Resource::Carbon,
    })
    .unwrap();
    build(&mut g, 0, 101, Kind::Furnace, 0);
    g.worlds[0]
        .buildings
        .get_mut(&101)
        .unwrap()
        .input
        .add(Resource::Ferrite, 20);
    g
}
#[test]
fn observed_world_is_immutable() {
    let mut g = powered_furnace();
    let before = g.worlds[0].clone();
    g.advance(200);
    assert_eq!(before, g.worlds[0]);
    assert_eq!(g.worlds[1].ticks, 200);
}
#[test]
fn switching_never_creates_ticks_or_items() {
    let mut g = Game::new(1);
    let n = g.total_items();
    for i in 0..100 {
        g.command(Command::Observe(Some(i % 2))).unwrap();
    }
    assert_eq!(g.ticks, 0);
    assert_eq!(n, g.total_items());
}
#[test]
fn machine_recipe_and_power() {
    let mut g = powered_furnace();
    g.command(Command::Observe(Some(1))).unwrap();
    g.advance(40);
    let b = &g.worlds[0].buildings[&101];
    assert_eq!(b.input.get(Resource::Ferrite), 16);
    assert_eq!(b.output.get(Resource::Alloy), 2);
    assert_eq!(g.worlds[0].buildings[&100].fuel, 1840);
}
#[test]
fn no_power_no_production() {
    let mut g = powered_furnace();
    g.worlds[0].buildings.remove(&100);
    g.observed = Some(1);
    g.advance(100);
    assert_eq!(g.worlds[0].buildings[&101].output.total(), 0);
    assert_eq!(g.worlds[0].buildings[&101].status, Status::NoPower);
}
#[test]
fn almost_empty_generator_cannot_supply_free_energy() {
    let mut g = powered_furnace();
    let b = g.worlds[0].buildings.get_mut(&100).unwrap();
    b.input = Inventory::default();
    b.fuel = 1;
    g.observed = Some(1);
    g.advance(100);
    assert_eq!(g.worlds[0].buildings[&101].progress, 0);
}
#[test]
fn output_backpressure_preserves_input() {
    let mut g = powered_furnace();
    let b = g.worlds[0].buildings.get_mut(&101).unwrap();
    b.output.add(Resource::Alloy, 24);
    let n = b.input.clone();
    g.observed = Some(1);
    g.advance(300);
    assert_eq!(g.worlds[0].buildings[&101].input, n);
    assert_eq!(g.worlds[0].buildings[&101].output.total(), 24);
}
#[test]
fn conveyor_conservation_many_seeds() {
    for seed in 0..50 {
        let mut g = Game::new(seed);
        for p in 10..20 {
            build(&mut g, 0, p, Kind::Conveyor, 0);
        }
        for p in 10..20 {
            g.worlds[0]
                .buildings
                .get_mut(&p)
                .unwrap()
                .input
                .add(Resource::Ferrite, 2);
        }
        let n = g.total_items();
        g.observed = Some(1);
        g.advance(500);
        assert_eq!(n, g.total_items());
    }
}
fn portals() -> Game {
    let mut g = Game::new(7);
    g.portals = true;
    g.cargo.add(Resource::Alloy, 40);
    for w in 0..2 {
        build(&mut g, w, 100, Kind::Generator, 0);
        g.command(Command::Load {
            world: w,
            pos: 100,
            resource: Resource::Carbon,
        })
        .unwrap();
        build(&mut g, w, 101, Kind::Portal, 0);
    }
    g.observed = Some(0);
    g.command(Command::Link {
        world: 0,
        pos: 101,
        target_world: 1,
        target_pos: 101,
    })
    .unwrap();
    g.worlds[0]
        .buildings
        .get_mut(&101)
        .unwrap()
        .input
        .add(Resource::Ferrite, 16);
    g
}
#[test]
fn portals_freeze_delivery_and_preserve_items() {
    let mut g = portals();
    g.worlds[0].buildings.get_mut(&100).unwrap().fuel = 2000;
    let n = g.total_items();
    g.observed = Some(1);
    let frozen = g.worlds[1].clone();
    g.advance(200);
    assert_eq!(frozen, g.worlds[1]);
    assert_eq!(g.shipments.len(), 16);
    assert_eq!(g.total_items(), n);
    g.observed = Some(0);
    g.advance(20);
    assert_eq!(g.delivered, 16);
    assert_eq!(g.total_items(), n);
}
#[test]
fn save_load_in_transit_is_exact() {
    let mut g = portals();
    g.observed = Some(1);
    g.advance(70);
    let p = std::env::temp_dir().join(format!("absence-transit-{}.json", std::process::id()));
    save::save(&g, &p).unwrap();
    let (mut loaded, _) = save::load(&p).unwrap();
    g.observed = None;
    loaded.observed = None;
    g.advance(300);
    loaded.advance(300);
    assert_eq!(
        serde_json::to_string(&g).unwrap(),
        serde_json::to_string(&loaded).unwrap()
    );
    let _ = std::fs::remove_file(&p);
}
#[test]
fn corrupt_save_keeps_backup() {
    let g = Game::new(5);
    let p = std::env::temp_dir().join(format!("absence-backup-{}.json", std::process::id()));
    save::save(&g, &p).unwrap();
    save::save(&g, &p).unwrap();
    let original = std::fs::read(p.with_extension("bak")).unwrap();
    std::fs::write(&p, "broken").unwrap();
    save::save(&g, &p).unwrap();
    assert_eq!(std::fs::read(p.with_extension("bak")).unwrap(), original);
    std::fs::write(&p, "broken").unwrap();
    assert!(save::load(&p).unwrap().1);
    let _ = std::fs::remove_file(&p);
    let _ = std::fs::remove_file(p.with_extension("bak"));
}
#[test]
fn deterministic_seeds_commands_and_modes() {
    for seed in 0..30 {
        let mut a = powered_furnace();
        a.seed = seed;
        let mut b = a.clone();
        a.step_mode = true;
        b.step_mode = false;
        a.observed = None;
        b.observed = None;
        a.advance(300);
        for _ in 0..300 {
            b.tick();
        }
        a.step_mode = false;
        assert_eq!(
            serde_json::to_string(&a).unwrap(),
            serde_json::to_string(&b).unwrap()
        );
        assert_eq!(Game::new(seed).worlds, Game::new(seed).worlds);
    }
}
#[test]
fn paused_universe_is_immutable() {
    let mut g = powered_furnace();
    g.paused = true;
    let before = serde_json::to_string(&g).unwrap();
    g.advance(500);
    assert_eq!(before, serde_json::to_string(&g).unwrap());
}
#[test]
fn undo_and_demolition_conserve_construction() {
    let mut g = Game::new(4);
    let n = g.cargo.clone();
    build(&mut g, 0, 0, Kind::Conveyor, 0);
    g.command(Command::Undo).unwrap();
    assert_eq!(n, g.cargo);
    build(&mut g, 0, 0, Kind::Storage, 0);
    g.command(Command::Load {
        world: 0,
        pos: 0,
        resource: Resource::Carbon,
    })
    .unwrap();
    assert!(g.command(Command::Undo).is_err());
    g.command(Command::Demolish { world: 0, pos: 0 }).unwrap();
    assert_eq!(n, g.cargo);
}
#[test]
fn incoming_reservation_prevents_demolition() {
    let mut g = portals();
    g.observed = Some(1);
    g.advance(20);
    assert!(g.command(Command::Demolish { world: 1, pos: 101 }).is_err());
}
#[test]
fn invalid_content_and_commands_are_rejected() {
    assert!(content::parse("[]").is_err());
    let mut g = Game::new(1);
    assert!(
        g.command(Command::Build {
            world: 100,
            pos: 0,
            kind: Kind::Extractor,
            dir: 0
        })
        .is_err()
    );
    assert!(
        g.command(Command::Build {
            world: 0,
            pos: 99999,
            kind: Kind::Generator,
            dir: 0
        })
        .is_err()
    );
    assert!(g.command(Command::Harvest { world: 1, pos: 20 }).is_err());
    g.validate().unwrap();
}
#[test]
fn demolition_with_full_cargo_is_atomic() {
    let mut g = Game::new(2);
    build(&mut g, 0, 0, Kind::Storage, 0);
    g.worlds[0]
        .buildings
        .get_mut(&0)
        .unwrap()
        .input
        .add(Resource::Ferrite, 100);
    g.cargo.add(Resource::Alloy, 60);
    let before = serde_json::to_string(&g).unwrap();
    assert!(g.command(Command::Demolish { world: 0, pos: 0 }).is_err());
    assert_eq!(before, serde_json::to_string(&g).unwrap());
}
#[test]
fn observer_transfers_are_bounded() {
    let mut g = Game::new(2);
    build(&mut g, 0, 0, Kind::Storage, 0);
    g.command(Command::Load {
        world: 0,
        pos: 0,
        resource: Resource::Carbon,
    })
    .unwrap();
    assert_eq!(g.worlds[0].buildings[&0].input.total(), 10);
    g.command(Command::Collect { world: 0, pos: 0 }).unwrap();
    assert_eq!(g.cargo.get(Resource::Carbon), 20);
}
#[test]
fn blocked_portal_has_bounded_reservations() {
    let mut g = portals();
    g.worlds[1]
        .buildings
        .get_mut(&101)
        .unwrap()
        .output
        .add(Resource::Silicate, 15);
    g.observed = Some(1);
    g.advance(500);
    assert_eq!(g.shipments.len(), 1);
    assert_eq!(g.worlds[0].buildings[&101].input.get(Resource::Ferrite), 15);
}
#[test]
fn invalid_save_indices_never_reach_tick() {
    let mut g = Game::new(1);
    g.observed = Some(8);
    assert!(g.validate().is_err());
    g.observed = Some(0);
    g.cargo.0[0] = u32::MAX;
    assert!(g.validate().is_err());
}
#[test]
fn recipes_cannot_hide_invalid_or_duplicate_inputs() {
    let mut recipes = content::builtin();
    recipes[0].inputs.push((Resource::Ferrite, 2));
    assert!(content::parse(&serde_json::to_string(&recipes).unwrap()).is_err());
    recipes = content::builtin();
    recipes[0].ticks = 0;
    assert!(content::parse(&serde_json::to_string(&recipes).unwrap()).is_err());
}
