use absence::{
    campaign::{Checkpoint, Contract, Goal},
    sim::*,
};
fn base(resource: Resource, amount: u32, goal: Goal) -> Game {
    let mut g = Game::new(4);
    g.portals = true;
    g.electronics = true;
    g.delivered = 20;
    for w in g.worlds.iter_mut().take(2) {
        w.produced.add(Resource::Alloy, 5);
    }
    g.engineering_tasks = vec![Contract {
        title: "Measured test".into(),
        world: 0,
        resource,
        amount,
        supplied: 0,
        goal,
        checkpoint: Checkpoint::default(),
    }];
    g
}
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
fn throughput_requires_multiple_real_windows_and_awards_once() {
    let mut g = base(
        Resource::Conductor,
        300,
        Goal::Throughput { per_minute: 24 },
    );
    build(&mut g, 100, Kind::Generator);
    g.command(Command::Load {
        world: 0,
        pos: 100,
        resource: Resource::Carbon,
    })
    .unwrap();
    build(&mut g, 101, Kind::Assembler);
    let b = g.worlds[0].buildings.get_mut(&101).unwrap();
    b.input.add(Resource::Alloy, 12);
    b.input.add(Resource::Silicate, 12);
    g.observed = Some(1);
    g.advance(50);
    assert!(!g.engineering_tasks[0].complete());
    g.advance(260);
    assert!(g.engineering_tasks[0].complete());
    let count = g
        .events
        .iter()
        .filter(|e| e.contains("Engineering verified"))
        .count();
    g.advance(200);
    assert_eq!(
        g.events
            .iter()
            .filter(|e| e.contains("Engineering verified"))
            .count(),
        count
    );
}
#[test]
fn partial_cycles_cannot_evade_manufacturing_energy_budget() {
    let mut g = base(Resource::Alloy, 1, Goal::Efficiency { max_energy: 50 });
    build(&mut g, 100, Kind::Generator);
    g.command(Command::Load {
        world: 0,
        pos: 100,
        resource: Resource::Carbon,
    })
    .unwrap();
    build(&mut g, 101, Kind::Furnace);
    g.worlds[0]
        .buildings
        .get_mut(&101)
        .unwrap()
        .input
        .add(Resource::Ferrite, 20);
    g.observed = Some(1);
    g.advance(300);
    assert_eq!(
        g.worlds[0].stats.production_energy[Resource::Alloy as usize],
        800
    );
    assert!(!g.engineering_tasks[0].complete());
}
#[test]
fn observed_worlds_cannot_progress_engineering_trials() {
    let mut g = base(Resource::Alloy, 300, Goal::Reliability);
    build(&mut g, 100, Kind::Generator);
    let before = g.engineering_tasks.clone();
    g.advance(1000);
    assert_eq!(before, g.engineering_tasks);
    assert_eq!(g.worlds[0].ticks, 0);
}
#[test]
fn automatic_goals_cannot_be_completed_by_consigning_stock() {
    let mut g = base(
        Resource::Conductor,
        300,
        Goal::Throughput { per_minute: 24 },
    );
    g.contracts[0] = g.engineering_tasks[0].clone();
    build(&mut g, 100, Kind::Storage);
    g.worlds[0]
        .buildings
        .get_mut(&100)
        .unwrap()
        .input
        .add(Resource::Conductor, 100);
    let before = serde_json::to_string(&g).unwrap();
    assert!(
        g.command(Command::Consign {
            world: 0,
            pos: 100,
            contract: 0
        })
        .is_err()
    );
    assert_eq!(before, serde_json::to_string(&g).unwrap());
}
#[test]
fn compact_attempt_resets_after_expansion_and_survives_save() {
    let mut g = base(Resource::Alloy, 3, Goal::Compact { max_tiles: 4 });
    build(&mut g, 100, Kind::Generator);
    g.command(Command::Load {
        world: 0,
        pos: 100,
        resource: Resource::Carbon,
    })
    .unwrap();
    build(&mut g, 101, Kind::Furnace);
    g.worlds[0]
        .buildings
        .get_mut(&101)
        .unwrap()
        .input
        .add(Resource::Ferrite, 20);
    g.observed = Some(1);
    g.advance(40);
    assert_eq!(g.engineering_tasks[0].supplied, 2);
    g.observed = Some(0);
    build(&mut g, 110, Kind::Conveyor);
    g.observed = Some(1);
    g.advance(1);
    assert_eq!(g.engineering_tasks[0].supplied, 0);
    g.observed = Some(0);
    g.command(Command::Demolish { world: 0, pos: 110 }).unwrap();
    g.observed = Some(1);
    let path = std::env::temp_dir().join(format!("absence-compact-{}.json", std::process::id()));
    absence::save::save(&g, &path).unwrap();
    let (mut loaded, _) = absence::save::load(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    loaded.advance(60);
    assert!(loaded.engineering_tasks[0].complete());
}
#[test]
fn logistics_trial_counts_distinct_actual_senders_and_resets_on_gaps() {
    let mut g = base(Resource::Alloy, 300, Goal::Logistics { sources: 2 });
    g.cargo.0 = [80; 7];
    g.worlds[2].unlocked = true;
    for w in 0..3 {
        g.observed = Some(w);
        g.command(Command::Build {
            world: w,
            pos: 100,
            kind: Kind::Portal,
            dir: 0,
        })
        .unwrap();
        g.command(Command::Build {
            world: w,
            pos: 101,
            kind: Kind::Generator,
            dir: 0,
        })
        .unwrap();
        g.command(Command::Load {
            world: w,
            pos: 101,
            resource: Resource::Carbon,
        })
        .unwrap();
        if w > 0 {
            g.command(Command::Link {
                world: w,
                pos: 100,
                target_world: 0,
                target_pos: 100,
            })
            .unwrap();
            g.worlds[w]
                .buildings
                .get_mut(&100)
                .unwrap()
                .input
                .add(Resource::Alloy, 12);
        }
    }
    g.observed = None;
    g.advance(101);
    assert_eq!(g.engineering_tasks[0].supplied, 100);
    assert!(g.worlds[0].stats.import_sources[1].get(Resource::Alloy) > 0);
    assert!(g.worlds[0].stats.import_sources[2].get(Resource::Alloy) > 0);
    // No outlet at the receiver: finite reservation/backpressure stops the flow.
    g.advance(300);
    assert_eq!(g.engineering_tasks[0].supplied, 0);
    assert!(!g.engineering_tasks[0].complete());
}
#[test]
fn reliability_requires_production_and_resets_when_power_is_interrupted() {
    let mut g = base(Resource::Alloy, 300, Goal::Reliability);
    build(&mut g, 100, Kind::Generator);
    g.command(Command::Load {
        world: 0,
        pos: 100,
        resource: Resource::Carbon,
    })
    .unwrap();
    build(&mut g, 101, Kind::Furnace);
    g.worlds[0]
        .buildings
        .get_mut(&101)
        .unwrap()
        .input
        .add(Resource::Ferrite, 24);
    g.observed = Some(1);
    g.advance(101);
    assert_eq!(g.engineering_tasks[0].supplied, 100);
    g.observed = Some(0);
    g.command(Command::Configure {
        world: 0,
        pos: 100,
        settings: absence::blueprint::Settings {
            enabled: false,
            ..Default::default()
        },
    })
    .unwrap();
    g.observed = Some(1);
    g.advance(100);
    assert_eq!(g.engineering_tasks[0].supplied, 0);
    g.advance(500);
    assert!(!g.engineering_tasks[0].complete());
}
