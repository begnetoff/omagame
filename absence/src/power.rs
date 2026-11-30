use crate::{sim::*, technology::Branch};
use std::collections::BTreeMap;
pub const POLE_LINK: usize = 6;
pub const POLE_COVER: usize = 3;
pub const BATTERY_CAPACITY: u32 = 1000;
pub const BATTERY_RATE: u32 = 10;
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Network {
    pub members: Vec<usize>,
    pub supply: u32,
    pub demand: u32,
    pub used: u32,
    pub stored: u32,
    pub capacity: u32,
    pub charged: u32,
    pub discharged: u32,
    pub source_capacity: u32,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PowerCache {
    pub dirty: bool,
    pub rebuilds: u64,
    pub assignment: BTreeMap<usize, usize>,
    pub networks: Vec<Network>,
    pub powered: Vec<bool>,
    pub edges: Vec<(usize, usize)>,
    jobs: Vec<(usize, u32)>,
}
impl Default for PowerCache {
    fn default() -> Self {
        Self {
            dirty: true,
            rebuilds: 0,
            assignment: BTreeMap::new(),
            networks: vec![],
            powered: vec![false; SIZE * SIZE],
            edges: vec![],
            jobs: vec![],
        }
    }
}
pub fn energy_kind(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::Extractor
            | Kind::Furnace
            | Kind::Assembler
            | Kind::Portal
            | Kind::Generator
            | Kind::Solar
            | Kind::Battery
            | Kind::PowerPole
            | Kind::PowerSwitch
    )
}
fn distance(a: usize, b: usize) -> usize {
    (a % SIZE).abs_diff(b % SIZE) + (a / SIZE).abs_diff(b / SIZE)
}
fn root(parent: &mut [usize], mut i: usize) -> usize {
    while parent[i] != i {
        parent[i] = parent[parent[i]];
        i = parent[i];
    }
    i
}
pub fn rebuild(world: &mut World) {
    if !world.power.dirty {
        return;
    }
    world.power.assignment.clear();
    world.power.edges.clear();
    world.power.networks.clear();
    world.power.rebuilds += 1;
    world.power.dirty = false;
    if world.legacy_power {
        let members = world
            .buildings
            .iter()
            .filter(|(_, b)| energy_kind(b.kind))
            .map(|(&p, _)| p)
            .collect::<Vec<_>>();
        for &p in &members {
            world.power.assignment.insert(p, 0);
        }
        world.power.networks.push(Network {
            members,
            ..Default::default()
        });
        return;
    }
    let poles: Vec<_> = world
        .buildings
        .iter()
        .filter(|(_, b)| b.enabled && matches!(b.kind, Kind::PowerPole | Kind::PowerSwitch))
        .map(|(&p, _)| p)
        .collect();
    let mut parents: Vec<usize> = (0..poles.len()).collect();
    for i in 0..poles.len() {
        for j in 0..i {
            if distance(poles[i], poles[j]) <= POLE_LINK {
                world.power.edges.push((poles[i], poles[j]));
                let a = root(&mut parents, i);
                let b = root(&mut parents, j);
                parents[a.max(b)] = a.min(b);
            }
        }
    }
    let mut groups = BTreeMap::new();
    for i in 0..poles.len() {
        let r = root(&mut parents, i);
        let next = groups.len();
        let group = *groups.entry(r).or_insert(next);
        if world.power.networks.len() <= group {
            world.power.networks.push(Network::default());
        }
    }
    for (&p, building) in &world.buildings {
        if !energy_kind(building.kind) {
            continue;
        }
        if let Some((index, _)) = poles
            .iter()
            .enumerate()
            .filter_map(|(i, &pole)| {
                let d = distance(p, pole);
                (d <= POLE_COVER).then_some((i, (d, pole)))
            })
            .min_by_key(|(_, key)| *key)
        {
            let r = root(&mut parents, index);
            let group = groups[&r];
            world.power.assignment.insert(p, group);
            world.power.networks[group].members.push(p);
        }
    }
}
pub fn dispatch(world: &mut World, demands: &[(usize, u32)]) {
    rebuild(world);
    world.power.powered.fill(false);
    world.supply = 0;
    world.demand = demands.iter().map(|(_, d)| *d).sum();
    for group in 0..world.power.networks.len() {
        let members = &world.power.networks[group].members;
        let mut solar = 0u32;
        let mut fuel_capacity = 0u32;
        let mut battery_capacity = 0u32;
        let mut stored = 0u32;
        for &p in members {
            let b = &world.buildings[&p];
            if b.kind == Kind::Battery {
                stored += b.energy;
            }
            if !b.enabled {
                continue;
            }
            match b.kind {
                Kind::Solar => solar += world.profile.solar,
                Kind::Generator => {
                    fuel_capacity += if b.input.get(Resource::Carbon) > 0 {
                        20
                    } else {
                        b.fuel.min(20)
                    }
                }
                Kind::Battery => {
                    battery_capacity += b.energy.min(BATTERY_RATE);
                }
                _ => {}
            }
        }
        let source_capacity = solar + fuel_capacity;
        let supply = source_capacity + battery_capacity;
        world.supply += supply;
        let mut work = std::mem::take(&mut world.power.jobs);
        work.clear();
        work.extend(
            demands
                .iter()
                .copied()
                .filter(|(p, _)| world.power.assignment.get(p) == Some(&group)),
        );
        work.sort_by_key(|(p, _)| (std::cmp::Reverse(world.buildings[p].priority), *p));
        let mut left = supply;
        let mut used = 0;
        for &(p, demand) in &work {
            if left >= demand {
                left -= demand;
                used += demand;
                world.power.powered[p] = true;
            }
        }
        let solar_for_jobs = used.min(solar);
        let mut fuel_draw = (used - solar_for_jobs).min(fuel_capacity);
        let mut discharge_left = used - solar_for_jobs - fuel_draw;
        let mut discharged_positions = vec![];
        let mut discharged = 0;
        for &p in members {
            let b = world.buildings.get_mut(&p).unwrap();
            if b.kind == Kind::Battery && b.enabled && discharge_left > 0 {
                let n = discharge_left.min(BATTERY_RATE).min(b.energy);
                b.energy -= n;
                discharge_left -= n;
                discharged += n;
                discharged_positions.push(p);
            }
        }
        let mut solar_left = solar - solar_for_jobs;
        let mut fuel_left = fuel_capacity - fuel_draw;
        let mut charged = 0;
        for &p in members {
            let b = world.buildings.get_mut(&p).unwrap();
            if b.kind != Kind::Battery || !b.enabled || discharged_positions.contains(&p) {
                continue;
            }
            let room = (BATTERY_CAPACITY - b.energy).min(BATTERY_RATE);
            let from_solar = room.min(solar_left);
            solar_left -= from_solar;
            let from_fuel = if b.routing == 1 {
                (room - from_solar).min(fuel_left)
            } else {
                0
            };
            fuel_left -= from_fuel;
            fuel_draw += from_fuel;
            b.energy += from_solar + from_fuel;
            charged += from_solar + from_fuel;
        }
        let actual_fuel = fuel_draw;
        for &p in members {
            let b = world.buildings.get_mut(&p).unwrap();
            if b.kind != Kind::Generator || !b.enabled {
                continue;
            }
            let cap = if b.input.get(Resource::Carbon) > 0 {
                20
            } else {
                b.fuel.min(20)
            };
            let draw = fuel_draw.min(cap);
            fuel_draw -= draw;
            if b.fuel < draw && b.input.take(Resource::Carbon, 1) {
                b.fuel += 2000;
                world.stats.consumed.add(Resource::Carbon, 1);
            }
            b.fuel -= draw;
            if draw > 0 {
                b.worked += 1;
            }
        }
        world.stats.energy_used += used as u64;
        world.stats.energy_generated += (solar + actual_fuel) as u64;
        let capacity = members
            .iter()
            .filter(|p| world.buildings[p].kind == Kind::Battery)
            .count() as u32
            * BATTERY_CAPACITY;
        let demand = work.iter().map(|(_, d)| *d).sum();
        world.power.jobs = work;
        let network = &mut world.power.networks[group];
        network.supply = supply;
        network.source_capacity = source_capacity;
        network.demand = demand;
        network.used = used;
        network.stored = stored + charged - discharged;
        network.capacity = capacity;
        network.charged = charged;
        network.discharged = discharged;
    }
}
impl Game {
    pub fn grid_mode(&mut self, w: usize, local: bool) -> Result<String, String> {
        self.editable(w, 0)?;
        if !self.research.has(Branch::Power) {
            return Err("Discover Power Engineering before changing grid mode".into());
        }
        self.worlds[w].legacy_power = !local;
        self.worlds[w].power.dirty = true;
        Ok(if local {
            "Local grids enabled. Connect sources and consumers to Power Poles."
        } else {
            "Starter bus restored"
        }
        .into())
    }
}
