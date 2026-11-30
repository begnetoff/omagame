use crate::content::{self, Recipe};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const SIZE: usize = 64;
pub const TPS: u32 = 10;
pub const CARGO_CAPACITY: u32 = 160;
pub const RESOURCES: [Resource; 7] = [
    Resource::Ferrite,
    Resource::Silicate,
    Resource::Carbon,
    Resource::Alloy,
    Resource::Conductor,
    Resource::Circuit,
    Resource::Crystal,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Resource {
    Ferrite,
    Silicate,
    Carbon,
    Alloy,
    Conductor,
    Circuit,
    Crystal,
}
impl Resource {
    pub fn name(self) -> &'static str {
        match self {
            Self::Conductor => "Conductors",
            Self::Circuit => "Circuits",
            _ => self.singular(),
        }
    }
    pub fn singular(self) -> &'static str {
        match self {
            Self::Ferrite => "Ferrite",
            Self::Silicate => "Silicate",
            Self::Carbon => "Carbon",
            Self::Alloy => "Alloy",
            Self::Conductor => "Conductor",
            Self::Circuit => "Circuit",
            Self::Crystal => "Crystal",
        }
    }
    pub fn symbol(self) -> &'static str {
        match self {
            Self::Ferrite => "Fe",
            Self::Silicate => "Si",
            Self::Carbon => "C",
            Self::Alloy => "Al",
            Self::Conductor => "Cu",
            Self::Circuit => "IC",
            Self::Crystal => "X",
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Inventory(pub [u32; 7]);
impl Inventory {
    pub fn get(&self, r: Resource) -> u32 {
        self.0[r as usize]
    }
    pub fn total(&self) -> u32 {
        self.0.iter().fold(0u32, |a, &b| a.saturating_add(b))
    }
    pub fn add(&mut self, r: Resource, n: u32) {
        self.0[r as usize] += n;
    }
    pub fn take(&mut self, r: Resource, n: u32) -> bool {
        if self.get(r) < n {
            false
        } else {
            self.0[r as usize] -= n;
            true
        }
    }
    pub fn has(&self, items: &[(Resource, u32)]) -> bool {
        items.iter().all(|&(r, n)| self.get(r) >= n)
    }
    pub fn first(&self) -> Option<Resource> {
        RESOURCES.into_iter().find(|&r| self.get(r) > 0)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Extractor,
    Conveyor,
    Furnace,
    Generator,
    Storage,
    Assembler,
    Portal,
}
pub const KINDS: [Kind; 7] = [
    Kind::Extractor,
    Kind::Conveyor,
    Kind::Furnace,
    Kind::Generator,
    Kind::Storage,
    Kind::Assembler,
    Kind::Portal,
];
impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Extractor => "Extractor",
            Self::Conveyor => "Conveyor",
            Self::Furnace => "Furnace",
            Self::Generator => "Generator",
            Self::Storage => "Storage",
            Self::Assembler => "Assembler",
            Self::Portal => "Portal",
        }
    }
    pub fn cost(self) -> Vec<(Resource, u32)> {
        use Resource::*;
        match self {
            Self::Extractor => vec![(Alloy, 5)],
            Self::Conveyor => vec![(Alloy, 1)],
            Self::Furnace => vec![(Alloy, 8)],
            Self::Generator => vec![(Alloy, 8)],
            Self::Storage => vec![(Alloy, 5)],
            Self::Assembler => vec![(Alloy, 10), (Conductor, 4)],
            Self::Portal => vec![(Alloy, 15), (Circuit, 5)],
        }
    }
    pub fn capacity(self) -> u32 {
        match self {
            Self::Storage => 100,
            Self::Conveyor => 2,
            Self::Portal => 16,
            _ => 24,
        }
    }
    pub fn description(self) -> &'static str {
        match self {
            Self::Extractor => {
                "Place on a deposit. Extracts 1 raw material every 10 ticks. Requires 2 power."
            }
            Self::Conveyor => {
                "Moves 2 items per second in the arrow direction. Drag to draw a line."
            }
            Self::Furnace => "Smelts 2 Ferrite into 1 Alloy. Supply raw material and 4 power.",
            Self::Generator => {
                "Burns Carbon to supply up to 20 power across this world's starter grid."
            }
            Self::Storage => {
                "A 100-item buffer. Receives from any side and outputs in the arrow direction."
            }
            Self::Assembler => {
                "Makes Conductors or Circuits. Set the recipe in the machine inspector."
            }
            Self::Portal => {
                "Sends one filtered item per second to a linked portal. Requires 3 power."
            }
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Status {
    Frozen,
    Working,
    MissingInput,
    OutputFull,
    NoPower,
    Depleted,
    Unlinked,
    Waiting,
}
impl Status {
    pub fn name(self) -> &'static str {
        match self {
            Self::Frozen => "Observation freeze",
            Self::Working => "Working",
            Self::MissingInput => "Missing input",
            Self::OutputFull => "Output full",
            Self::NoPower => "Insufficient power",
            Self::Depleted => "Deposit depleted",
            Self::Unlinked => "No destination",
            Self::Waiting => "Waiting for portal",
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Building {
    pub id: u64,
    pub kind: Kind,
    pub dir: u8,
    pub input: Inventory,
    pub output: Inventory,
    pub progress: u32,
    pub recipe: usize,
    pub fuel: u32,
    pub status: Status,
    pub destination: Option<(usize, usize, u64)>,
    pub filter: Option<Resource>,
    pub built_at: u64,
}
impl Building {
    fn new(kind: Kind, dir: u8, id: u64, ticks: u64) -> Self {
        Self {
            id,
            kind,
            dir: dir % 4,
            input: Inventory::default(),
            output: Inventory::default(),
            progress: 0,
            recipe: if kind == Kind::Assembler { 1 } else { 0 },
            fuel: 0,
            status: Status::Frozen,
            destination: None,
            filter: None,
            built_at: ticks,
        }
    }
    pub fn input_room(&self) -> u32 {
        let shared = if matches!(self.kind, Kind::Storage | Kind::Conveyor) {
            self.output.total()
        } else {
            0
        };
        self.kind
            .capacity()
            .saturating_sub(self.input.total().saturating_add(shared))
    }
    pub fn accepts(&self, r: Resource, recipes: &[Recipe]) -> bool {
        match self.kind {
            Kind::Generator => r == Resource::Carbon,
            Kind::Furnace | Kind::Assembler => {
                recipes[self.recipe].inputs.iter().any(|(x, _)| *x == r)
            }
            Kind::Extractor => false,
            _ => true,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Deposit {
    pub resource: Resource,
    pub amount: u32,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct World {
    pub name: String,
    pub terrain: Vec<u8>,
    pub deposits: Vec<Option<Deposit>>,
    pub buildings: BTreeMap<usize, Building>,
    pub ticks: u64,
    pub supply: u32,
    pub demand: u32,
    pub produced: Inventory,
}
fn noise(mut n: u64) -> u64 {
    n = n.wrapping_add(0x9e3779b97f4a7c15);
    n = (n ^ (n >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    n = (n ^ (n >> 27)).wrapping_mul(0x94d049bb133111eb);
    n ^ (n >> 31)
}
impl World {
    fn generate(seed: u64, index: usize) -> Self {
        let mut w = Self {
            name: if index == 0 { "Origin" } else { "Foundry" }.into(),
            terrain: vec![0; SIZE * SIZE],
            deposits: vec![None; SIZE * SIZE],
            buildings: BTreeMap::new(),
            ticks: 0,
            supply: 0,
            demand: 0,
            produced: Inventory::default(),
        };
        for y in 0..SIZE {
            for x in 0..SIZE {
                let i = y * SIZE + x;
                let n = noise(seed ^ i as u64);
                w.terrain[i] = ((n % 10 < 2) as u8) + 2 * (n.is_multiple_of(79) as u8);
            }
        }
        let patches = [
            (26, 29, Resource::Ferrite),
            (37, 27, Resource::Silicate),
            (28, 38, Resource::Carbon),
            (42, 39, Resource::Crystal),
            (15, 19, Resource::Ferrite),
            (47, 17, Resource::Carbon),
            (18, 43, Resource::Silicate),
        ];
        for (cx, cy, r) in patches {
            for dy in -3i32..=3 {
                for dx in -3i32..=3 {
                    if dx * dx + dy * dy
                        <= 8 + (noise(seed ^ ((cx + dx) + (cy + dy) * 64) as u64) % 4) as i32
                    {
                        let i = ((cy + dy) * 64 + cx + dx) as usize;
                        w.deposits[i] = Some(Deposit {
                            resource: r,
                            amount: 150 + (noise(seed ^ i as u64) % 250) as u32,
                        });
                        w.terrain[i] = 0;
                    }
                }
            }
        }
        w
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shipment {
    pub world: usize,
    pub pos: usize,
    pub target: u64,
    pub resource: Resource,
    pub amount: u32,
    pub ready: u64,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Game {
    pub seed: u64,
    pub ticks: u64,
    pub worlds: Vec<World>,
    pub observed: Option<usize>,
    pub paused: bool,
    pub step_mode: bool,
    pub cargo: Inventory,
    pub recipes: Vec<Recipe>,
    pub electronics: bool,
    pub portals: bool,
    pub shipments: Vec<Shipment>,
    pub delivered: u32,
    pub next_id: u64,
    pub events: Vec<String>,
    pub undo: Vec<(usize, usize, u64)>,
}
#[derive(Clone, Debug)]
pub enum Command {
    Observe(Option<usize>),
    Build {
        world: usize,
        pos: usize,
        kind: Kind,
        dir: u8,
    },
    Demolish {
        world: usize,
        pos: usize,
    },
    Rotate {
        world: usize,
        pos: usize,
    },
    Harvest {
        world: usize,
        pos: usize,
    },
    Load {
        world: usize,
        pos: usize,
        resource: Resource,
    },
    Collect {
        world: usize,
        pos: usize,
    },
    Recipe {
        world: usize,
        pos: usize,
        recipe: usize,
    },
    Link {
        world: usize,
        pos: usize,
        target_world: usize,
        target_pos: usize,
    },
    Filter {
        world: usize,
        pos: usize,
        resource: Option<Resource>,
    },
    Research,
    Handcraft(Resource),
    Undo,
    Pause,
    StepMode,
}
impl Game {
    pub fn new(seed: u64) -> Self {
        let mut cargo = Inventory::default();
        for (r, n) in [
            (Resource::Alloy, 40),
            (Resource::Conductor, 20),
            (Resource::Circuit, 10),
            (Resource::Carbon, 20),
        ] {
            cargo.add(r, n);
        }
        Self {
            seed,
            ticks: 0,
            worlds: vec![World::generate(seed, 0), World::generate(seed ^ 0x5eeed, 1)],
            observed: Some(0),
            paused: false,
            step_mode: false,
            cargo,
            recipes: content::builtin(),
            electronics: false,
            portals: false,
            shipments: vec![],
            delivered: 0,
            next_id: 1,
            events: vec!["Signal acquired. Observation arrests local time.".into()],
            undo: vec![],
        }
    }
    pub fn event(&mut self, text: impl Into<String>) {
        self.events.push(text.into());
        if self.events.len() > 50 {
            self.events.remove(0);
        }
    }
    fn editable(&self, w: usize, p: usize) -> Result<(), String> {
        if w >= self.worlds.len() || p >= SIZE * SIZE {
            Err("Invalid world or coordinates".into())
        } else if self.observed != Some(w) {
            Err("Observe this world before editing".into())
        } else {
            Ok(())
        }
    }
    pub fn command(&mut self, c: Command) -> Result<String, String> {
        use Command::*;
        match c {
            Observe(w) => {
                if w.is_some_and(|x| x >= self.worlds.len()) {
                    return Err("Unknown world".into());
                }
                self.observed = w;
                Ok(if let Some(i) = w {
                    format!("Observing {}. Local time is frozen.", self.worlds[i].name)
                } else {
                    "Telemetry only. Both worlds are unobserved.".into()
                })
            }
            Pause => {
                self.paused = !self.paused;
                Ok(if self.paused {
                    "Universe paused"
                } else {
                    "Universe resumed"
                }
                .into())
            }
            StepMode => {
                self.step_mode = !self.step_mode;
                Ok(if self.step_mode {
                    "Step mode enabled"
                } else {
                    "Continuous mode enabled"
                }
                .into())
            }
            Build {
                world: w,
                pos: p,
                kind,
                dir,
            } => {
                self.editable(w, p)?;
                if self.worlds[w].buildings.contains_key(&p) {
                    return Err("Tile is occupied".into());
                }
                if kind == Kind::Portal && !self.portals {
                    return Err("Discover Interconnection to build portals".into());
                }
                if kind == Kind::Extractor
                    && self.worlds[w].deposits[p]
                        .as_ref()
                        .is_none_or(|d| d.amount == 0)
                {
                    return Err("Extractors require a resource deposit".into());
                }
                let cost = kind.cost();
                if !self.cargo.has(&cost) {
                    return Err("Not enough construction materials".into());
                }
                for (r, n) in cost {
                    self.cargo.take(r, n);
                }
                let id = self.next_id;
                self.next_id += 1;
                let built_at = self.worlds[w].ticks;
                self.worlds[w]
                    .buildings
                    .insert(p, Building::new(kind, dir, id, built_at));
                self.undo.push((w, p, id));
                if self.undo.len() > 256 {
                    self.undo.remove(0);
                }
                Ok(format!("{} built", kind.name()))
            }
            Demolish { world: w, pos: p } => {
                self.editable(w, p)?;
                let b = self.worlds[w]
                    .buildings
                    .get(&p)
                    .ok_or("Select a building")?;
                if self.shipments.iter().any(|s| s.target == b.id) {
                    return Err(
                        "Incoming shipment reserved. Let it arrive before demolition.".into(),
                    );
                }
                let cost = b.kind.cost();
                let n =
                    cost.iter().map(|(_, n)| n).sum::<u32>() + b.input.total() + b.output.total();
                if self.cargo.total() + n > CARGO_CAPACITY {
                    return Err("Observer cargo full. Empty it before demolition.".into());
                }
                let b = self.worlds[w].buildings.remove(&p).unwrap();
                for r in RESOURCES {
                    self.cargo.add(r, b.input.get(r) + b.output.get(r));
                }
                for (r, n) in cost {
                    self.cargo.add(r, n);
                }
                Ok("Building dismantled. Materials recovered.".into())
            }
            Rotate { world: w, pos: p } => {
                self.editable(w, p)?;
                let b = self.worlds[w]
                    .buildings
                    .get_mut(&p)
                    .ok_or("Select a building")?;
                b.dir = (b.dir + 1) % 4;
                Ok("Output rotated".into())
            }
            Harvest { world: w, pos: p } => {
                self.editable(w, p)?;
                let d = self.worlds[w].deposits[p]
                    .as_mut()
                    .ok_or("Select a resource deposit")?;
                let n = 3.min(d.amount).min(CARGO_CAPACITY - self.cargo.total());
                if n == 0 {
                    return Err("Deposit depleted or cargo full".into());
                }
                d.amount -= n;
                self.cargo.add(d.resource, n);
                Ok(format!("Hand extracted {n} {}", d.resource.name()))
            }
            Load {
                world: w,
                pos: p,
                resource: r,
            } => {
                self.editable(w, p)?;
                let b = self.worlds[w]
                    .buildings
                    .get_mut(&p)
                    .ok_or("Select a building")?;
                if !b.accepts(r, &self.recipes) {
                    return Err("This machine does not accept that resource".into());
                }
                let n = 10.min(self.cargo.get(r)).min(b.input_room());
                if n == 0 {
                    return Err("No material available or input full".into());
                }
                self.cargo.take(r, n);
                b.input.add(r, n);
                Ok(format!("Loaded {n} {}", r.name()))
            }
            Collect { world: w, pos: p } => {
                self.editable(w, p)?;
                let b = self.worlds[w]
                    .buildings
                    .get_mut(&p)
                    .ok_or("Select a building")?;
                let mut left = 10.min(CARGO_CAPACITY - self.cargo.total());
                let initial = left;
                for inv in [&mut b.output, &mut b.input] {
                    for r in RESOURCES {
                        let n = inv.get(r).min(left);
                        inv.take(r, n);
                        self.cargo.add(r, n);
                        left -= n;
                    }
                }
                if initial == left {
                    return Err("Nothing to collect or cargo full".into());
                }
                Ok(format!("Collected {} items", initial - left))
            }
            Recipe {
                world: w,
                pos: p,
                recipe,
            } => {
                self.editable(w, p)?;
                let r = self.recipes.get(recipe).ok_or("Unknown recipe")?;
                if r.research && !self.electronics {
                    return Err("Discover Electronics first".into());
                }
                let b = self.worlds[w]
                    .buildings
                    .get_mut(&p)
                    .ok_or("Select a building")?;
                if r.machine != b.kind {
                    return Err("Recipe is incompatible with this machine".into());
                }
                b.recipe = recipe;
                b.progress = 0;
                Ok(format!("Recipe set: {}", r.name))
            }
            Link {
                world: w,
                pos: p,
                target_world: tw,
                target_pos: tp,
            } => {
                self.editable(w, p)?;
                if tw == w {
                    return Err("A portal must lead to another world".into());
                }
                let target = self
                    .worlds
                    .get(tw)
                    .and_then(|x| x.buildings.get(&tp))
                    .ok_or("Destination portal not found")?;
                if target.kind != Kind::Portal {
                    return Err("Destination must be a portal".into());
                }
                let id = target.id;
                let b = self.worlds[w]
                    .buildings
                    .get_mut(&p)
                    .ok_or("Select a portal")?;
                if b.kind != Kind::Portal {
                    return Err("Select a portal".into());
                }
                b.destination = Some((tw, tp, id));
                Ok("Portal destination linked".into())
            }
            Filter {
                world: w,
                pos: p,
                resource,
            } => {
                self.editable(w, p)?;
                let b = self.worlds[w]
                    .buildings
                    .get_mut(&p)
                    .ok_or("Select a portal")?;
                if b.kind != Kind::Portal {
                    return Err("Select a portal".into());
                }
                b.filter = resource;
                Ok("Portal filter updated".into())
            }
            Research => {
                if !self.electronics {
                    let n: u32 = self
                        .worlds
                        .iter()
                        .map(|w| w.produced.get(Resource::Alloy))
                        .sum();
                    if n < 5 {
                        return Err("Produce 5 Alloy in furnaces to discover Electronics".into());
                    }
                    if !self
                        .cargo
                        .has(&[(Resource::Alloy, 2), (Resource::Conductor, 4)])
                    {
                        return Err("Research needs 2 Alloy and 4 Conductors in cargo".into());
                    }
                    self.cargo.take(Resource::Alloy, 2);
                    self.cargo.take(Resource::Conductor, 4);
                    self.electronics = true;
                    self.event("Electronics discovered. Circuit fabrication is available.");
                    Ok("Electronics unlocked".into())
                } else if !self.portals {
                    let n: u32 = self
                        .worlds
                        .iter()
                        .map(|w| w.produced.get(Resource::Circuit))
                        .sum();
                    if n < 4 {
                        return Err("Fabricate 4 Circuits to discover Interconnection".into());
                    }
                    self.portals = true;
                    self.event(
                        "Interconnection discovered. Build and link a portal in each world.",
                    );
                    Ok("Portals unlocked".into())
                } else {
                    Err("All first-epoch technologies discovered".into())
                }
            }
            Handcraft(r) => {
                let (inputs, n) = match r {
                    Resource::Alloy => (vec![(Resource::Ferrite, 2), (Resource::Carbon, 1)], 1),
                    Resource::Conductor => (vec![(Resource::Alloy, 1), (Resource::Silicate, 1)], 2),
                    _ => return Err("This resource requires industrial production".into()),
                };
                if !self.cargo.has(&inputs) {
                    return Err("Missing handcraft ingredients".into());
                }
                for (r, n) in inputs {
                    self.cargo.take(r, n);
                }
                self.cargo.add(r, n);
                Ok(format!("Handcrafted {n} {}", r.name()))
            }
            Undo => {
                let &(w, p, id) = self.undo.last().ok_or("Nothing to undo")?;
                self.editable(w, p)?;
                let b = self.worlds[w]
                    .buildings
                    .get(&p)
                    .ok_or("Building no longer exists")?;
                if b.id != id
                    || b.built_at != self.worlds[w].ticks
                    || b.input.total() + b.output.total() > 0
                    || b.fuel > 0
                {
                    return Err(
                        "Cannot undo after simulation or loading. Dismantle instead.".into(),
                    );
                }
                self.command(Demolish { world: w, pos: p })?;
                self.undo.pop();
                Ok("Construction undone".into())
            }
        }
    }
    /// One deterministic global tick. Observation and global pause are authoritative.
    pub fn tick(&mut self) {
        if self.paused {
            return;
        }
        self.ticks += 1;
        let active: Vec<bool> = (0..self.worlds.len())
            .map(|i| self.observed != Some(i))
            .collect();
        let mut keep = Vec::new();
        for s in self.shipments.drain(..) {
            if active[s.world]
                && s.ready <= self.ticks
                && let Some(b) = self.worlds[s.world].buildings.get_mut(&s.pos)
                && b.id == s.target
                && b.output.total() + s.amount <= b.kind.capacity()
            {
                b.output.add(s.resource, s.amount);
                self.delivered += s.amount;
                continue;
            }
            keep.push(s);
        }
        self.shipments = keep;
        for (wi, is_active) in active.iter().enumerate() {
            if !is_active {
                continue;
            }
            let w = &mut self.worlds[wi];
            w.ticks += 1;
            // Stage buffers, then move one item per conveyor interval from a stable snapshot.
            for b in w.buildings.values_mut() {
                if matches!(b.kind, Kind::Conveyor | Kind::Storage)
                    && let Some(r) = b.input.first()
                    && b.output.total() < b.kind.capacity()
                {
                    b.input.take(r, 1);
                    b.output.add(r, 1);
                }
            }
            if w.ticks.is_multiple_of(5) {
                let mut moves = vec![];
                for (&p, b) in &w.buildings {
                    if let Some(r) = b.output.first()
                        && let Some(q) = neighbor(p, b.dir)
                        && let Some(t) = w.buildings.get(&q)
                        && t.accepts(r, &self.recipes)
                        && t.input_room() > 0
                    {
                        moves.push((p, q, r));
                    }
                }
                for (p, q, r) in moves {
                    let target = w.buildings.get(&q).unwrap();
                    if target.input_room() > 0 {
                        w.buildings.get_mut(&p).unwrap().output.take(r, 1);
                        w.buildings.get_mut(&q).unwrap().input.add(r, 1);
                    }
                }
            }
            let mut demands = BTreeMap::new();
            for (&p, b) in &mut w.buildings {
                let mut demand = 0;
                b.status = Status::Working;
                match b.kind {
                    Kind::Extractor => {
                        if w.deposits[p].as_ref().is_none_or(|d| d.amount == 0) {
                            b.status = Status::Depleted;
                        } else if b.output.total() >= b.kind.capacity() {
                            b.status = Status::OutputFull;
                        } else {
                            demand = 2;
                        }
                    }
                    Kind::Furnace | Kind::Assembler => {
                        let r = &self.recipes[b.recipe];
                        if b.output.total() + r.outputs.iter().map(|(_, n)| n).sum::<u32>()
                            > b.kind.capacity()
                        {
                            b.status = Status::OutputFull;
                        } else if !b.input.has(&r.inputs) {
                            b.status = Status::MissingInput;
                        } else {
                            demand = r.power;
                        }
                    }
                    Kind::Portal => {
                        if b.destination.is_none() {
                            b.status = Status::Unlinked;
                        } else if b
                            .filter
                            .map_or_else(|| b.input.total() == 0, |r| b.input.get(r) == 0)
                        {
                            b.status = Status::MissingInput;
                        } else {
                            demand = 3;
                        }
                    }
                    Kind::Generator => {
                        if b.fuel == 0 && b.input.get(Resource::Carbon) == 0 {
                            b.status = Status::MissingInput;
                        }
                    }
                    _ => {
                        if b.output.total() >= b.kind.capacity() {
                            b.status = Status::OutputFull;
                        }
                    }
                }
                if demand > 0 {
                    demands.insert(p, demand);
                }
            }
            w.demand = demands.values().sum();
            w.supply = w
                .buildings
                .values()
                .filter(|b| b.kind == Kind::Generator)
                .map(|b| {
                    if b.input.get(Resource::Carbon) > 0 {
                        20
                    } else {
                        b.fuel.min(20)
                    }
                })
                .sum();
            let mut available = w.supply;
            let mut used = 0;
            for (p, d) in demands {
                let b = w.buildings.get_mut(&p).unwrap();
                if available < d {
                    b.status = Status::NoPower;
                    continue;
                }
                available -= d;
                used += d;
                match b.kind {
                    Kind::Extractor => {
                        b.progress += 1;
                        if b.progress >= 10 {
                            b.progress = 0;
                            let deposit = w.deposits[p].as_mut().unwrap();
                            deposit.amount -= 1;
                            b.output.add(deposit.resource, 1);
                            w.produced.add(deposit.resource, 1);
                        }
                    }
                    Kind::Furnace | Kind::Assembler => {
                        let r = &self.recipes[b.recipe];
                        b.progress += if wi == 1 && b.kind == Kind::Furnace {
                            2
                        } else {
                            1
                        };
                        if b.progress >= r.ticks {
                            b.progress = 0;
                            for &(r, n) in &r.inputs {
                                b.input.take(r, n);
                            }
                            for &(r, n) in &r.outputs {
                                b.output.add(r, n);
                                w.produced.add(r, n);
                            }
                        }
                    }
                    _ => {}
                }
            }
            // Fuel is prepaid in integer energy units: no idle burn, no rounding exploit.
            for b in w
                .buildings
                .values_mut()
                .filter(|b| b.kind == Kind::Generator)
            {
                let capacity = if b.input.get(Resource::Carbon) > 0 {
                    20
                } else {
                    b.fuel.min(20)
                };
                let draw = used.min(capacity);
                used -= draw;
                if b.fuel < draw && b.input.take(Resource::Carbon, 1) {
                    b.fuel += 2000;
                }
                b.fuel = b.fuel.saturating_sub(draw);
            }
        }
        // Portal sends are globally ordered; arrivals never mutate an observed world.
        for (wi, is_active) in active.iter().enumerate() {
            if !is_active || !self.worlds[wi].ticks.is_multiple_of(10) {
                continue;
            }
            let positions: Vec<usize> = self.worlds[wi]
                .buildings
                .iter()
                .filter(|(_, b)| b.kind == Kind::Portal && b.status == Status::Working)
                .map(|(&p, _)| p)
                .collect();
            for p in positions {
                let b = &self.worlds[wi].buildings[&p];
                let Some((tw, tp, id)) = b.destination else {
                    continue;
                };
                let Some(r) = b.filter.filter(|&r| b.input.get(r) > 0).or_else(|| {
                    if b.filter.is_none() {
                        b.input.first()
                    } else {
                        None
                    }
                }) else {
                    continue;
                };
                let target = self.worlds.get(tw).and_then(|w| w.buildings.get(&tp));
                let reserved: u32 = self
                    .shipments
                    .iter()
                    .filter(|s| s.target == id)
                    .map(|s| s.amount)
                    .sum();
                if target.is_none_or(|t| {
                    t.id != id
                        || t.kind != Kind::Portal
                        || t.output.total() + reserved >= t.kind.capacity()
                }) || self.shipments.len() >= 64
                {
                    self.worlds[wi].buildings.get_mut(&p).unwrap().status = Status::Waiting;
                    continue;
                }
                self.worlds[wi]
                    .buildings
                    .get_mut(&p)
                    .unwrap()
                    .input
                    .take(r, 1);
                self.shipments.push(Shipment {
                    world: tw,
                    pos: tp,
                    target: id,
                    resource: r,
                    amount: 1,
                    ready: self.ticks + 10,
                });
            }
        }
    }
    pub fn advance(&mut self, n: u32) {
        for _ in 0..n {
            self.tick();
        }
    }
    pub fn objective_complete(&self) -> bool {
        self.delivered >= 20
            && self
                .worlds
                .iter()
                .all(|w| w.produced.get(Resource::Alloy) >= 5)
            && self.portals
    }
    pub fn total_items(&self) -> u64 {
        self.cargo.total() as u64
            + self
                .worlds
                .iter()
                .flat_map(|w| w.buildings.values())
                .map(|b| (b.input.total() + b.output.total()) as u64)
                .sum::<u64>()
            + self.shipments.iter().map(|s| s.amount as u64).sum::<u64>()
    }
    pub fn validate(&self) -> Result<(), String> {
        if self.worlds.len() != 2
            || self.observed.is_some_and(|w| w >= 2)
            || self.cargo.total() > CARGO_CAPACITY
            || self.shipments.len() > 64
            || self.events.len() > 50
            || self.undo.len() > 256
        {
            return Err("Invalid universe dimensions or limits".into());
        }
        content::parse(&serde_json::to_string(&self.recipes).map_err(|e| e.to_string())?)?;
        let mut ids = std::collections::BTreeSet::new();
        for w in &self.worlds {
            if w.terrain.len() != SIZE * SIZE || w.deposits.len() != SIZE * SIZE {
                return Err("Invalid map dimensions".into());
            }
            for (&p, b) in &w.buildings {
                if p >= SIZE * SIZE
                    || b.dir > 3
                    || b.recipe >= self.recipes.len()
                    || (matches!(b.kind, Kind::Storage | Kind::Conveyor)
                        && b.input.total().saturating_add(b.output.total()) > b.kind.capacity())
                    || b.input.total() > b.kind.capacity()
                    || b.output.total() > b.kind.capacity()
                    || b.fuel > 2000
                    || b.id == 0
                    || b.id >= self.next_id
                    || !ids.insert(b.id)
                {
                    return Err("Invalid building data".into());
                }
                if matches!(b.kind, Kind::Furnace | Kind::Assembler)
                    && self.recipes[b.recipe].machine != b.kind
                {
                    return Err("Incompatible saved recipe".into());
                }
                if let Some((tw, tp, _)) = b.destination
                    && (tw >= 2 || tp >= SIZE * SIZE)
                {
                    return Err("Invalid portal address".into());
                }
            }
        }
        for s in &self.shipments {
            if s.world >= 2
                || s.pos >= SIZE * SIZE
                || s.amount != 1
                || self.worlds[s.world]
                    .buildings
                    .get(&s.pos)
                    .is_none_or(|b| b.id != s.target || b.kind != Kind::Portal)
            {
                return Err("Invalid shipment".into());
            }
        }
        Ok(())
    }
}
pub fn neighbor(p: usize, d: u8) -> Option<usize> {
    let (x, y) = (p % SIZE, p / SIZE);
    match d % 4 {
        0 => (x + 1 < SIZE).then_some(p + 1),
        1 => (y + 1 < SIZE).then_some(p + SIZE),
        2 => x.checked_sub(1).map(|_| p - 1),
        _ => y.checked_sub(1).map(|_| p - SIZE),
    }
}
