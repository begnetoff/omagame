use absence::{blueprint, save, sim::*};
fn build(g: &mut Game, p: usize, k: Kind) {
    g.command(Command::Build {
        world: 0,
        pos: p,
        kind: k,
        dir: 0,
    })
    .unwrap();
}
#[test]
fn lab_has_unlimited_building_and_cannot_save_or_spawn_test_devices_in_campaign() {
    let mut lab = Game::laboratory(7);
    let stock = lab.cargo.clone();
    for p in 100..140 {
        build(&mut lab, p, Kind::Solar);
    }
    assert_eq!(stock, lab.cargo);
    let path =
        std::env::temp_dir().join(format!("absence-lab-forbidden-{}.json", std::process::id()));
    assert!(save::save(&lab, &path).is_err());
    assert!(!path.exists());
    let mut campaign = Game::new(7);
    assert!(
        campaign
            .command(Command::Build {
                world: 0,
                pos: 100,
                kind: Kind::LabSource,
                dir: 0
            })
            .is_err()
    );
    assert!(
        campaign
            .command(Command::LabConditions {
                world: 0,
                solar: 6,
                smelting: 3
            })
            .is_err()
    );
}
#[test]
fn lab_exports_configuration_without_test_sources_or_stock() {
    let mut lab = Game::laboratory(7);
    build(&mut lab, 100, Kind::LabSource);
    build(&mut lab, 101, Kind::Furnace);
    lab.worlds[0]
        .buildings
        .get_mut(&101)
        .unwrap()
        .input
        .add(Resource::Ferrite, 20);
    let blueprint = blueprint::capture(&lab, 0, 100, 101, "Module".into()).unwrap();
    assert_eq!(blueprint.entries.len(), 1);
    assert_eq!(blueprint.entries[0].kind, Kind::Furnace);
    let mut campaign = Game::new(7);
    campaign
        .command(Command::PlaceBlueprint {
            world: 0,
            pos: 100,
            blueprint,
        })
        .unwrap();
    assert_eq!(campaign.worlds[0].buildings[&101].input.total(), 0);
}
#[test]
fn lab_experiments_are_bounded_and_deterministic() {
    let mut a = Game::laboratory(7);
    build(&mut a, 100, Kind::LabSource);
    build(&mut a, 101, Kind::Storage);
    let before = serde_json::to_string(&a).unwrap();
    assert!(a.run_experiment(1001).is_err());
    assert_eq!(before, serde_json::to_string(&a).unwrap());
    let mut b = a.clone();
    let first = a.run_experiment(100).unwrap();
    let second = b.run_experiment(100).unwrap();
    assert_eq!(first.produced, second.produced);
    assert_eq!(
        serde_json::to_string(&a).unwrap(),
        serde_json::to_string(&b).unwrap()
    );
    assert_eq!(a.observed, Some(0));
    assert_eq!(first.produced.get(Resource::Ferrite), 10);
}
