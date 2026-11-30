use absence::{
    blueprint::{self, Blueprint, Settings},
    sim::*,
};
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
fn capture_contains_configuration_but_no_state() {
    let mut g = Game::new(4);
    build(&mut g, 100, Kind::Storage);
    g.worlds[0]
        .buildings
        .get_mut(&100)
        .unwrap()
        .input
        .add(Resource::Ferrite, 20);
    let b = blueprint::capture(&g, 0, 100, 100, "Buffer".into()).unwrap();
    let text = b.encode().unwrap();
    assert!(!text.contains("Ferrite"));
    assert!(!text.contains("fuel"));
    assert_eq!(b.cost().get(Resource::Alloy), 5);
    g.command(Command::PlaceBlueprint {
        world: 0,
        pos: 101,
        blueprint: b,
    })
    .unwrap();
    assert_eq!(g.worlds[0].buildings[&101].input.total(), 0);
}
#[test]
fn placement_and_grouped_undo_are_atomic() {
    let mut g = Game::new(4);
    let b = blueprint::examples().remove(2);
    let before = g.cargo.clone();
    g.command(Command::PlaceBlueprint {
        world: 0,
        pos: 100,
        blueprint: b,
    })
    .unwrap();
    assert_eq!(g.worlds[0].buildings.len(), 4);
    g.command(Command::Undo).unwrap();
    assert!(g.worlds[0].buildings.is_empty());
    assert_eq!(g.cargo, before);
}
#[test]
fn late_placement_failure_does_not_spend_or_build() {
    let mut g = Game::new(4);
    build(&mut g, 102, Kind::Conveyor);
    let before = serde_json::to_string(&g).unwrap();
    let b = blueprint::examples().remove(2);
    assert!(
        g.command(Command::PlaceBlueprint {
            world: 0,
            pos: 100,
            blueprint: b
        })
        .is_err()
    );
    assert_eq!(before, serde_json::to_string(&g).unwrap());
}
#[test]
fn transforms_roundtrip_and_reflect_routing() {
    let original = blueprint::examples().remove(2);
    let mut b = original.clone();
    for _ in 0..4 {
        b.rotate();
    }
    assert_eq!(b, original);
    b.mirror_x();
    assert!(b.entries.iter().all(|e| e.settings.mirrored));
    b.mirror_x();
    assert_eq!(b, original);
    b.mirror_y();
    b.mirror_y();
    assert_eq!(b, original);
    assert_eq!(b, Blueprint::decode(&b.encode().unwrap()).unwrap());
}
#[test]
fn malicious_or_oversized_import_is_rejected() {
    assert!(Blueprint::decode("{}").is_err());
    let mut v = serde_json::to_value(blueprint::examples().remove(1)).unwrap();
    v["execute"] = serde_json::json!("anything");
    assert!(Blueprint::decode(&v.to_string()).is_err());
    v.as_object_mut().unwrap().remove("execute");
    v["entries"][1]["x"] = v["entries"][0]["x"].clone();
    v["entries"][1]["y"] = v["entries"][0]["y"].clone();
    assert!(Blueprint::decode(&v.to_string()).is_err());
    assert!(Blueprint::decode(&" ".repeat(300000)).is_err());
}
#[test]
fn bulk_demolition_preserves_stock_and_refuses_partial_refunds() {
    let mut g = Game::new(4);
    build(&mut g, 100, Kind::Storage);
    build(&mut g, 101, Kind::Storage);
    g.worlds[0]
        .buildings
        .get_mut(&101)
        .unwrap()
        .input
        .add(Resource::Ferrite, 90);
    let before = serde_json::to_string(&g).unwrap();
    assert!(
        g.command(Command::DemolishArea {
            world: 0,
            positions: vec![100, 101]
        })
        .is_err()
    );
    assert_eq!(before, serde_json::to_string(&g).unwrap());
    g.worlds[0].buildings.get_mut(&101).unwrap().input = Inventory::default();
    let cargo = g.cargo.total();
    g.command(Command::DemolishArea {
        world: 0,
        positions: vec![100, 101],
    })
    .unwrap();
    assert_eq!(g.cargo.total(), cargo + 10);
}
#[test]
fn invalid_configuration_does_not_modify_machine() {
    let mut g = Game::new(3);
    build(&mut g, 100, Kind::Furnace);
    let before = serde_json::to_string(&g).unwrap();
    assert!(
        g.command(Command::Configure {
            world: 0,
            pos: 100,
            settings: Settings {
                recipe: Some("circuits".into()),
                ..Settings::default()
            }
        })
        .is_err()
    );
    assert_eq!(before, serde_json::to_string(&g).unwrap());
}
#[test]
fn recipe_changes_return_incompatible_and_excess_input_without_loss() {
    let mut g = Game::new(4);
    g.electronics = true;
    build(&mut g, 100, Kind::Furnace);
    g.worlds[0]
        .buildings
        .get_mut(&100)
        .unwrap()
        .input
        .add(Resource::Ferrite, 24);
    let n = g.total_items();
    let recipe = g
        .recipes
        .iter()
        .position(|r| r.id == "carbothermal")
        .unwrap();
    g.command(Command::Recipe {
        world: 0,
        pos: 100,
        recipe,
    })
    .unwrap();
    assert_eq!(g.total_items(), n);
    assert_eq!(g.worlds[0].buildings[&100].input.get(Resource::Ferrite), 16);
    assert_eq!(g.cargo.get(Resource::Ferrite), 8);
}
#[test]
fn recipe_change_with_no_refund_room_is_atomic() {
    let mut g = Game::new(4);
    g.electronics = true;
    build(&mut g, 100, Kind::Furnace);
    g.worlds[0]
        .buildings
        .get_mut(&100)
        .unwrap()
        .input
        .add(Resource::Ferrite, 24);
    g.cargo
        .add(Resource::Silicate, CARGO_CAPACITY - g.cargo.total());
    let before = serde_json::to_string(&g).unwrap();
    let recipe = g
        .recipes
        .iter()
        .position(|r| r.id == "carbothermal")
        .unwrap();
    assert!(
        g.command(Command::Recipe {
            world: 0,
            pos: 100,
            recipe
        })
        .is_err()
    );
    assert_eq!(before, serde_json::to_string(&g).unwrap());
}
