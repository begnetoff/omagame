use absence::{save, sim::*};
fn legacy_bytes(g: &Game) -> Vec<u8> {
    let mut value = serde_json::to_value(g).unwrap();
    let o = value.as_object_mut().unwrap();
    for key in ["blueprints", "research", "lab", "engineering_tasks"] {
        o.remove(key);
    }
    let undo = o.get_mut("undo").unwrap().as_array_mut().unwrap();
    for action in undo {
        let w = action["world"].clone();
        let p = action["placements"][0][0].clone();
        let id = action["placements"][0][1].clone();
        *action = serde_json::json!([w, p, id]);
    }
    for contract in o.get_mut("contracts").unwrap().as_array_mut().unwrap() {
        let c = contract.as_object_mut().unwrap();
        c.remove("goal");
        c.remove("checkpoint");
    }
    for shipment in o.get_mut("shipments").unwrap().as_array_mut().unwrap() {
        shipment.as_object_mut().unwrap().remove("source");
    }
    let worlds = o.get_mut("worlds").unwrap().as_array_mut().unwrap();
    worlds.truncate(2);
    for w in worlds {
        let w = w.as_object_mut().unwrap();
        for key in ["stats", "unlocked", "legacy_power"] {
            w.remove(key);
        }
        w.get_mut("profile")
            .unwrap()
            .as_object_mut()
            .unwrap()
            .remove("kind");
        for b in w
            .get_mut("buildings")
            .unwrap()
            .as_object_mut()
            .unwrap()
            .values_mut()
        {
            let b = b.as_object_mut().unwrap();
            for key in [
                "priority",
                "routing",
                "enabled",
                "mirrored",
                "limit",
                "interval",
                "worked",
                "idle",
                "transferred",
                "energy",
                "process_energy",
            ] {
                b.remove(key);
            }
        }
    }
    o.get_mut("recipes")
        .unwrap()
        .as_array_mut()
        .unwrap()
        .truncate(5);
    let payload = serde_json::to_string(&value).unwrap();
    let mut checksum = 0xcbf29ce484222325u64;
    for b in payload.bytes() {
        checksum ^= b as u64;
        checksum = checksum.wrapping_mul(0x100000001b3);
    }
    serde_json::to_vec(
        &serde_json::json!({"version":2,"checksum":format!("{checksum:016x}"),"payload":payload}),
    )
    .unwrap()
}
#[test]
fn v2_factories_transit_and_technology_migrate_without_stock_loss() {
    let mut g = Game::new(7421);
    g.portals = true;
    g.electronics = true;
    g.cargo.add(Resource::Alloy, 30);
    for w in 0..2 {
        g.observed = Some(w);
        for (p, k) in [(100, Kind::Generator), (102, Kind::Portal)] {
            g.command(Command::Build {
                world: w,
                pos: p,
                kind: k,
                dir: 0,
            })
            .unwrap();
        }
        g.command(Command::Load {
            world: w,
            pos: 100,
            resource: Resource::Carbon,
        })
        .unwrap();
    }
    g.observed = Some(0);
    g.command(Command::Link {
        world: 0,
        pos: 102,
        target_world: 1,
        target_pos: 102,
    })
    .unwrap();
    g.worlds[0]
        .buildings
        .get_mut(&102)
        .unwrap()
        .input
        .add(Resource::Ferrite, 2);
    g.observed = Some(1);
    g.advance(20);
    let bytes = legacy_bytes(&g);
    let mut loaded = save::decode(&bytes).unwrap();
    assert_eq!(loaded.total_items(), g.total_items());
    let mut expected = g.shipments.clone();
    for s in &mut expected {
        s.source = None;
    }
    assert_eq!(loaded.shipments, expected);
    assert_eq!(loaded.cargo, g.cargo);
    assert_eq!(loaded.worlds[0].deposits, g.worlds[0].deposits);
    assert_eq!(loaded.worlds[0].ticks, g.worlds[0].ticks);
    assert!(loaded.worlds[0].legacy_power);
    assert!(!loaded.worlds[2].unlocked);
    assert!(!loaded.worlds[3].unlocked);
    assert!(loaded.portals && loaded.electronics);
    let mut second = loaded.clone();
    loaded.observed = None;
    second.observed = None;
    loaded.advance(100);
    second.advance(100);
    assert_eq!(
        serde_json::to_string(&loaded).unwrap(),
        serde_json::to_string(&second).unwrap()
    );
    let path = std::env::temp_dir().join(format!("absence-v2-migrate-{}.json", std::process::id()));
    std::fs::write(&path, &bytes).unwrap();
    save::save(&loaded, &path).unwrap();
    assert_eq!(std::fs::read(path.with_extension("bak")).unwrap(), bytes);
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_file(path.with_extension("bak"));
}
#[test]
fn oversized_save_cannot_replace_a_valid_slot_or_backup() {
    let dir = std::env::temp_dir().join(format!("absence-save-bound-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("slot.json");
    let mut g = Game::new(7421);
    save::save(&g, &path).unwrap();
    let previous = std::fs::read(&path).unwrap();
    g.events.push("x".repeat(16 * 1024 * 1024));
    assert!(save::save(&g, &path).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), previous);
    assert!(!path.with_extension("bak").exists());
    save::load(&path).unwrap();
    std::fs::remove_dir_all(dir).unwrap();
}
