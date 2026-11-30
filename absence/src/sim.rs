use crate::{
    blueprint::{Blueprint, Settings},
    construction::UndoBatch,
};
use crate::{
    campaign::{self, Contract},
    content::{self, Recipe},
    worldgen::{self, Landmark, WorldProfile, noise},
};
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
        self.0[r as usize] = self.0[r as usize].saturating_add(n);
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
    Solar,
    Splitter,
    UndergroundIn,
    UndergroundOut,
    PowerPole,
    Battery,
    PowerSwitch,
    LabSource,
    LabSink,
}
pub const KINDS: [Kind; 16] = [
    Kind::Extractor,
    Kind::Conveyor,
    Kind::Furnace,
    Kind::Generator,
    Kind::Storage,
    Kind::Assembler,
    Kind::Portal,
    Kind::Solar,
    Kind::Splitter,
    Kind::UndergroundIn,
    Kind::UndergroundOut,
    Kind::PowerPole,
    Kind::Battery,
    Kind::PowerSwitch,
    Kind::LabSource,
    Kind::LabSink,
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
            Self::Solar => "Solar array",
            Self::Splitter => "Splitter",
            Self::UndergroundIn => "Tunnel entry",
            Self::UndergroundOut => "Tunnel exit",
            Self::PowerPole => "Power Pole",
            Self::Battery => "Battery",
            Self::PowerSwitch => "Grid Switch",
            Self::LabSource => "Test Source",
            Self::LabSink => "Test Sink",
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
            Self::Solar => vec![(Alloy, 12), (Conductor, 4)],
            Self::Splitter => vec![(Alloy, 2), (Conductor, 1)],
            Self::UndergroundIn | Self::UndergroundOut => vec![(Alloy, 3), (Conductor, 1)],
            Self::LabSource | Self::LabSink => vec![],
            Self::PowerPole => vec![(Alloy, 1), (Conductor, 1)],
            Self::Battery => vec![(Alloy, 12), (Conductor, 4), (Circuit, 2)],
            Self::PowerSwitch => vec![(Alloy, 2), (Conductor, 2)],
        }
    }
    pub fn capacity(self) -> u32 {
        match self {
            Self::Storage => 100,
            Self::Conveyor => 2,
            Self::Splitter => 4,
            Self::UndergroundIn | Self::UndergroundOut => 8,
            Self::Portal => 16,
            _ => 24,
        }
    }
    pub fn description(self) -> &'static str {
        match self {
            Self::UndergroundIn => {
                "Sends to the nearest aligned Tunnel exit within six tiles. Eight shared buffer slots; two items per second."
            }
            Self::UndergroundOut => {
                "Receives an aligned Tunnel entry and outputs forward. Buffers remain bounded through saves and dismantling."
            }
            Self::PowerPole => {
                "Links other poles within six Manhattan tiles and powers structures within three. Local grids must be enabled for spatial wiring."
            }
            Self::Battery => {
                "Stores up to 1,000 energy. Charges or discharges at most 10 per tick. Solar-only charging by default; fuel charging is optional."
            }
            Self::PowerSwitch => {
                "An enabled bridge joins nearby Power Poles. Disable it to split a grid. It uses the same link and coverage distances."
            }
            Self::LabSource => {
                "LAB ONLY. Supplies one selected item every ten active ticks from an external test reservoir. Not captured in blueprints."
            }
            Self::LabSink => {
                "LAB ONLY. Consumes one test item every five active ticks. Not captured in blueprints."
            }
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
            Self::Solar => {
                "Converts local starlight to power without Carbon. Output depends on this world. Requires Electronics."
            }
            Self::Splitter => {
                "Balances items between the forward and right outputs. A filter sends only that material forward; others turn right."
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
    Disabled,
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
            Self::Waiting => "Waiting for transport",
            Self::Disabled => "Disabled by player",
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
    #[serde(default)]
    pub route: u8,
    #[serde(default = "normal_priority")]
    pub priority: u8,
    #[serde(default)]
    pub routing: u8,
    #[serde(default = "enabled_by_default")]
    pub enabled: bool,
    #[serde(default)]
    pub mirrored: bool,
    #[serde(default = "default_limit")]
    pub limit: u32,
    #[serde(default = "default_interval")]
    pub interval: u32,
    #[serde(default)]
    pub worked: u64,
    #[serde(default)]
    pub idle: u64,
    #[serde(default)]
    pub transferred: u64,
    #[serde(default)]
    pub energy: u32,
    #[serde(default)]
    pub process_energy: u64,
}
fn normal_priority() -> u8 {
    1
}
fn enabled_by_default() -> bool {
    true
}
fn default_limit() -> u32 {
    100
}
fn default_interval() -> u32 {
    5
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
            filter: if kind == Kind::LabSource {
                Some(Resource::Ferrite)
            } else {
                None
            },
            built_at: ticks,
            route: 0,
            priority: 1,
            routing: 0,
            enabled: true,
            mirrored: false,
            limit: 100,
            interval: if kind == Kind::LabSource { 10 } else { 5 },
            worked: 0,
            idle: 0,
            transferred: 0,
            energy: 0,
            process_energy: 0,
        }
    }
    pub fn input_room(&self) -> u32 {
        let shared = if matches!(
            self.kind,
            Kind::Storage
                | Kind::Conveyor
                | Kind::Splitter
                | Kind::UndergroundIn
                | Kind::UndergroundOut
        ) {
            self.output.total()
        } else {
            0
        };
        self.kind
            .capacity()
            .min(self.limit)
            .saturating_sub(self.input.total().saturating_add(shared))
    }
    pub fn input_room_for(&self, r: Resource, recipes: &[Recipe]) -> u32 {
        if !self.accepts(r, recipes) {
            return 0;
        }
        let room = self.input_room();
        if matches!(self.kind, Kind::Furnace | Kind::Assembler) {
            let recipe = &recipes[self.recipe];
            let batch: u32 = recipe.inputs.iter().map(|(_, n)| *n).sum();
            let amount = recipe
                .inputs
                .iter()
                .find(|(resource, _)| *resource == r)
                .map_or(0, |(_, n)| *n);
            let quota = self.kind.capacity() / batch * amount;
            room.min(quota.saturating_sub(self.input.get(r)))
        } else {
            room
        }
    }
    pub fn accepts(&self, r: Resource, recipes: &[Recipe]) -> bool {
        if !self.enabled {
            return false;
        }
        if matches!(
            self.kind,
            Kind::Conveyor
                | Kind::Storage
                | Kind::UndergroundIn
                | Kind::UndergroundOut
                | Kind::LabSink
        ) && self.filter.is_some_and(|f| f != r)
        {
            return false;
        }
        match self.kind {
            Kind::Generator => r == Resource::Carbon,
            Kind::Furnace | Kind::Assembler => {
                recipes[self.recipe].inputs.iter().any(|(x, _)| *x == r)
            }
            Kind::Extractor
            | Kind::Solar
            | Kind::PowerPole
            | Kind::Battery
            | Kind::PowerSwitch
            | Kind::LabSource => false,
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
    #[serde(default = "enabled_by_default")]
    pub unlocked: bool,
    #[serde(default)]
    pub stats: crate::statistics::Statistics,
    #[serde(default = "enabled_by_default")]
    pub legacy_power: bool,
    #[serde(skip)]
    pub power: crate::power::PowerCache,
    pub terrain: Vec<u8>,
    pub deposits: Vec<Option<Deposit>>,
    pub buildings: BTreeMap<usize, Building>,
    pub ticks: u64,
    #[serde(default)]
    pub layout_revision: u64,
    pub supply: u32,
    pub demand: u32,
    pub produced: Inventory,
    #[serde(default)]
    pub profile: WorldProfile,
    #[serde(default)]
    pub landmarks: Vec<Landmark>,
    #[serde(skip)]
    runtime: WorldRuntime,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct WorldRuntime {
    moves: Vec<(usize, usize, Resource)>,
    demands: Vec<(usize, u32)>,
    footprint_revision: Option<u64>,
    footprint: usize,
}
impl World {
    pub fn industrial_footprint(&self) -> usize {
        self.runtime.footprint
    }
    pub(crate) fn refresh_layout_metrics(&mut self) {
        if self.runtime.footprint_revision == Some(self.layout_revision) {
            return;
        }
        let positions: Vec<_> = self
            .buildings
            .iter()
            .filter(|(_, b)| !matches!(b.kind, Kind::LabSource | Kind::LabSink))
            .map(|(&p, _)| p)
            .collect();
        self.runtime.footprint = if let (Some(x0), Some(x1), Some(y0), Some(y1)) = (
            positions.iter().map(|p| p % SIZE).min(),
            positions.iter().map(|p| p % SIZE).max(),
            positions.iter().map(|p| p / SIZE).min(),
            positions.iter().map(|p| p / SIZE).max(),
        ) {
            (x1 - x0 + 1) * (y1 - y0 + 1)
        } else {
            0
        };
        self.runtime.footprint_revision = Some(self.layout_revision);
    }
    pub(crate) fn generate(seed: u64, index: usize) -> Self {
        let mut w = Self {
            name: ["Origin", "Foundry", "Cryosphere", "Fracture"][index].into(),
            unlocked: index < 2,
            stats: Default::default(),
            legacy_power: true,
            power: Default::default(),
            terrain: vec![0; SIZE * SIZE],
            deposits: vec![None; SIZE * SIZE],
            buildings: BTreeMap::new(),
            ticks: 0,
            layout_revision: 0,
            supply: 0,
            demand: 0,
            produced: Inventory::default(),
            profile: WorldProfile::seeded(seed, index),
            landmarks: worldgen::patches(seed),
            runtime: WorldRuntime::default(),
        };
        for y in 0..SIZE {
            for x in 0..SIZE {
                let i = y * SIZE + x;
                let n = noise(seed ^ i as u64);
                w.terrain[i] = ((n % 10 < 2) as u8) + 2 * (n.is_multiple_of(79) as u8);
            }
        }
        if index == 2 {
            w.landmarks[4].resource = Resource::Crystal;
        }
        if index == 3 {
            w.landmarks[5].resource = Resource::Crystal;
        }
        for patch in &w.landmarks {
            let (cx, cy, r) = (patch.x as i32, patch.y as i32, patch.resource);
            for dy in -3i32..=3 {
                for dx in -3i32..=3 {
                    if dx * dx + dy * dy
                        <= 8 + (noise(seed ^ ((cx + dx) + (cy + dy) * 64) as u64) % 4) as i32
                    {
                        let i = ((cy + dy) * 64 + cx + dx) as usize;
                        let mut amount = (150 + (noise(seed ^ i as u64) % 250) as u32)
                            * w.profile.richness
                            / 100;
                        if cx == 26 && cy == 29 && dx == 0 && dy == 0 {
                            amount = amount.max(400);
                        }
                        w.deposits[i] = Some(Deposit {
                            resource: r,
                            amount,
                        });
                        w.terrain[i] = 0;
                    }
                }
            }
        }
        if index == 3 {
            for p in 0..SIZE * SIZE {
                let (x, y) = (p % SIZE, p / SIZE);
                if w.deposits[p].is_none()
                    && x.abs_diff(26) + y.abs_diff(29) > 6
                    && noise(seed ^ p as u64).is_multiple_of(7)
                {
                    w.terrain[p] = 3;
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
    #[serde(default)]
    pub source: Option<usize>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Game {
    pub seed: u64,
    #[serde(default)]
    pub lab: bool,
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
    pub undo: Vec<UndoBatch>,
    #[serde(default = "crate::blueprint::examples")]
    pub blueprints: Vec<Blueprint>,
    #[serde(default)]
    pub contracts: Vec<Contract>,
    #[serde(default)]
    pub engineering_tasks: Vec<Contract>,
    #[serde(default)]
    pub survey: u32,
    #[serde(default)]
    pub research: crate::technology::Research,
    #[serde(skip)]
    portal_positions: Vec<(usize, usize)>,
}
#[derive(Clone, Debug)]
pub enum Command {
    Observe(Option<usize>),
    Library(crate::blueprint::LibraryCommand),
    Discover(crate::technology::Branch),
    LabConditions {
        world: usize,
        solar: u32,
        smelting: u32,
    },
    GridMode {
        world: usize,
        local: bool,
    },
    PlaceBlueprint {
        world: usize,
        pos: usize,
        blueprint: Blueprint,
    },
    DemolishArea {
        world: usize,
        positions: Vec<usize>,
    },
    RotateArea {
        world: usize,
        positions: Vec<usize>,
    },
    Configure {
        world: usize,
        pos: usize,
        settings: Settings,
    },
    Replace {
        world: usize,
        pos: usize,
        kind: Kind,
    },
    Consign {
        world: usize,
        pos: usize,
        contract: usize,
    },
    NextSurvey,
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
            lab: false,
            ticks: 0,
            worlds: (0..4)
                .map(|i| World::generate(seed ^ if i == 0 { 0 } else { 0x5eeed * i as u64 }, i))
                .collect(),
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
            blueprints: crate::blueprint::examples(),
            contracts: campaign::contracts(seed, 0),
            engineering_tasks: campaign::engineering_tasks(seed),
            survey: 0,
            research: Default::default(),
            portal_positions: vec![],
        }
    }
    pub fn event(&mut self, text: impl Into<String>) {
        self.events.push(text.into());
        if self.events.len() > 50 {
            self.events.remove(0);
        }
    }
    pub(crate) fn editable(&self, w: usize, p: usize) -> Result<(), String> {
        if w >= self.worlds.len() || p >= SIZE * SIZE || !self.worlds[w].unlocked {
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
            Library(command) => self.edit_library(command),
            Discover(branch) => self.discover(branch),
            GridMode { world, local } => self.grid_mode(world, local),
            LabConditions {
                world,
                solar,
                smelting,
            } => self.lab_conditions(world, solar, smelting),
            PlaceBlueprint {
                world,
                pos,
                blueprint,
            } => self.place_blueprint(world, pos, &blueprint),
            DemolishArea { world, positions } => self.demolish_area(world, &positions),
            RotateArea { world, positions } => self.rotate_area(world, &positions),
            Configure {
                world,
                pos,
                settings,
            } => self.configure(world, pos, settings),
            Replace { world, pos, kind } => self.replace_logistics(world, pos, kind),
            Consign {
                world: w,
                pos: p,
                contract: index,
            } => {
                self.editable(w, p)?;
                if !self.objective_complete() {
                    return Err("Establish the First Signal to accept commissions".into());
                }
                let contract = self.contracts.get_mut(index).ok_or("Unknown commission")?;
                if contract.goal != crate::campaign::Goal::Supply {
                    return Err(
                        "This engineering objective is verified automatically by simulation".into(),
                    );
                }
                if contract.world != w {
                    return Err("Deliver this commission in its requested world".into());
                }
                if contract.complete() {
                    return Err("This commission is already fulfilled".into());
                }
                let b = self.worlds[w]
                    .buildings
                    .get_mut(&p)
                    .ok_or("Select a Storage or Portal with the requested goods")?;
                if !matches!(b.kind, Kind::Storage | Kind::Portal) {
                    return Err("Commissions accept goods from Storage or Portals".into());
                }
                let r = contract.resource;
                let n = (contract.amount - contract.supplied).min(b.input.get(r) + b.output.get(r));
                if n == 0 {
                    return Err("The selected buffer has none of the requested resource".into());
                }
                let from_output = n.min(b.output.get(r));
                b.output.take(r, from_output);
                b.input.take(r, n - from_output);
                contract.supplied += n;
                self.worlds[w].stats.consumed.add(r, n);
                let message = format!("Consigned {n} {} to {}", r.name(), contract.title);
                if contract.complete() {
                    let title = contract.title.clone();
                    self.event(format!("Commission fulfilled: {title}."));
                }
                Ok(message)
            }
            NextSurvey => {
                if !self.objective_complete() || !self.contracts.iter().all(Contract::complete) {
                    return Err(
                        "Complete all current commissions before beginning another survey".into(),
                    );
                }
                if self.survey >= 1000 {
                    return Err("Survey archive is complete. The sandbox remains open.".into());
                }
                self.survey += 1;
                self.contracts = campaign::contracts(self.seed, self.survey);
                self.event(format!(
                    "Survey {} commissioned. New industrial requests received.",
                    self.survey + 1
                ));
                Ok("Next survey begun".into())
            }
            Observe(w) => {
                if w.is_some_and(|x| x >= self.worlds.len() || !self.worlds[x].unlocked) {
                    return Err("Unknown world".into());
                }
                self.observed = w;
                Ok(if let Some(i) = w {
                    format!("Observing {}. Local time is frozen.", self.worlds[i].name)
                } else {
                    "Telemetry only. All open worlds are unobserved.".into()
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
                if matches!(kind, Kind::LabSource | Kind::LabSink) && !self.lab {
                    return Err("Test devices are restricted to Engineering Lab".into());
                }
                if self.worlds[w].profile.kind == crate::worldgen::WorldType::Fracture
                    && self.worlds[w].terrain[p] == 3
                {
                    return Err("A spatial rift cannot support structures. Route around it or cross underground.".into());
                }
                if matches!(kind, Kind::PowerPole | Kind::Battery | Kind::PowerSwitch)
                    && !self.research.power
                {
                    return Err("Discover Power Engineering to build grid infrastructure".into());
                }
                if matches!(kind, Kind::UndergroundIn | Kind::UndergroundOut)
                    && !self.research.logistics
                {
                    return Err(
                        "Discover Logistics Engineering to build Underground Conveyors".into(),
                    );
                }
                if self.worlds[w].buildings.contains_key(&p) {
                    return Err("Tile is occupied".into());
                }
                if kind == Kind::Solar && !self.electronics {
                    return Err("Discover Electronics to build Solar arrays".into());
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
                if !self.lab && !self.cargo.has(&cost) {
                    return Err("Not enough construction materials".into());
                }
                if !self.lab {
                    for (r, n) in cost {
                        self.cargo.take(r, n);
                    }
                }
                let id = self.next_id;
                self.next_id += 1;
                let built_at = self.worlds[w].ticks;
                let mut building = Building::new(kind, dir, id, built_at);
                if matches!(kind, Kind::Furnace | Kind::Assembler) {
                    building.recipe = self
                        .recipes
                        .iter()
                        .position(|r| {
                            r.id == if kind == Kind::Furnace {
                                "alloy"
                            } else {
                                "conductors"
                            }
                        })
                        .ok_or("Default recipe is missing")?;
                }
                self.worlds[w].buildings.insert(p, building);
                self.worlds[w].power.dirty = true;
                self.worlds[w].layout_revision += 1;
                self.undo.push(UndoBatch {
                    world: w,
                    placements: vec![(p, id)],
                });
                if self.undo.len() > 128 {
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
                if !self.lab && self.cargo.total() + n > CARGO_CAPACITY {
                    return Err("Observer cargo full. Empty it before demolition.".into());
                }
                let b = self.worlds[w].buildings.remove(&p).unwrap();
                self.worlds[w].power.dirty = true;
                self.worlds[w].layout_revision += 1;
                if !self.lab {
                    for r in RESOURCES {
                        self.cargo.add(r, b.input.get(r) + b.output.get(r));
                    }
                    for (r, n) in cost {
                        self.cargo.add(r, n);
                    }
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
                let n = 10
                    .min(if self.lab { 10 } else { self.cargo.get(r) })
                    .min(b.input_room_for(r, &self.recipes));
                if n == 0 {
                    return Err("No cargo stock available or this ingredient input is full".into());
                }
                if !self.lab {
                    self.cargo.take(r, n);
                }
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
            Recipe { world, pos, recipe } => self.set_recipe(world, pos, recipe),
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
                if !matches!(b.kind, Kind::Portal | Kind::Splitter) {
                    return Err("Select a Portal or Splitter".into());
                }
                b.filter = resource;
                Ok("Routing filter updated".into())
            }
            Research => {
                if !self.electronics {
                    let n: u32 = self
                        .worlds
                        .iter()
                        .map(|w| w.produced.get(Resource::Alloy))
                        .fold(0, u32::saturating_add);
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
                        .fold(0, u32::saturating_add);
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
            Undo => self.undo_construction(),
        }
    }
    /// One deterministic global tick. Observation and global pause are authoritative.
    pub fn tick(&mut self) {
        if self.paused {
            return;
        }
        self.ticks += 1;
        let active: [bool; 4] =
            std::array::from_fn(|i| self.worlds[i].unlocked && self.observed != Some(i));
        self.shipments.retain(|s| {
            if active[s.world]
                && s.ready <= self.ticks
                && let Some(b) = self.worlds[s.world].buildings.get_mut(&s.pos)
                && b.id == s.target
                && b.output.total() + s.amount <= b.kind.capacity()
            {
                b.output.add(s.resource, s.amount);
                self.worlds[s.world]
                    .stats
                    .imported
                    .add(s.resource, s.amount);
                if let Some(source) = s.source {
                    self.worlds[s.world].stats.import_sources[source].add(s.resource, s.amount);
                }
                self.delivered += s.amount;
                false
            } else {
                true
            }
        });
        for (wi, is_active) in active.iter().enumerate() {
            if !is_active {
                continue;
            }
            let w = &mut self.worlds[wi];
            if w.stats.history.is_empty() {
                w.record_statistics(self.ticks - 1);
            }
            w.ticks += 1;
            w.refresh_layout_metrics();
            w.stats.blocked = false;
            // Stage buffers, then move one item per conveyor interval from a stable snapshot.
            for b in w.buildings.values_mut() {
                if b.enabled
                    && matches!(
                        b.kind,
                        Kind::Conveyor
                            | Kind::Storage
                            | Kind::Splitter
                            | Kind::UndergroundIn
                            | Kind::UndergroundOut
                    )
                    && let Some(r) = b.input.first()
                    && b.output.total() < b.kind.capacity()
                {
                    b.input.take(r, 1);
                    b.output.add(r, 1);
                }
            }
            if self.lab {
                for b in w.buildings.values_mut() {
                    if !b.enabled {
                        continue;
                    }
                    if b.kind == Kind::LabSource
                        && w.ticks.is_multiple_of(b.interval.max(10) as u64)
                        && b.output.total() < b.kind.capacity()
                    {
                        let r = b.filter.unwrap_or(Resource::Ferrite);
                        b.output.add(r, 1);
                        w.produced.add(r, 1);
                    }
                    if b.kind == Kind::LabSink
                        && w.ticks.is_multiple_of(b.interval as u64)
                        && let Some(r) = b.input.first()
                    {
                        b.input.take(r, 1);
                        w.stats.consumed.add(r, 1);
                    }
                }
            }
            if w.ticks.is_multiple_of(5) {
                w.runtime.moves.clear();
                for (&p, b) in &w.buildings {
                    if !b.enabled || !w.ticks.is_multiple_of(b.interval as u64) {
                        continue;
                    }
                    'resource: for r in RESOURCES.into_iter().filter(|&r| b.output.get(r) > 0) {
                        for q in crate::logistics::destinations(w, p, b, r)
                            .into_iter()
                            .flatten()
                        {
                            if w.buildings
                                .get(&q)
                                .is_some_and(|t| t.input_room_for(r, &self.recipes) > 0)
                            {
                                w.runtime.moves.push((p, q, r));
                                break 'resource;
                            }
                        }
                    }
                }
                for &(p, q, r) in &w.runtime.moves {
                    if w.buildings
                        .get(&q)
                        .unwrap()
                        .input_room_for(r, &self.recipes)
                        > 0
                    {
                        let source = w.buildings.get_mut(&p).unwrap();
                        source.output.take(r, 1);
                        source.transferred += 1;
                        if source.kind == Kind::Splitter
                            && source.filter.is_none()
                            && source.routing == 0
                        {
                            source.route ^= 1;
                        }
                        w.buildings.get_mut(&q).unwrap().input.add(r, 1);
                    }
                }
            }
            w.runtime.demands.clear();

            for (&p, b) in &mut w.buildings {
                let mut demand = 0;
                if !b.enabled {
                    b.idle += 1;
                    b.status = Status::Disabled;
                    continue;
                }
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
                        if r.world.is_some_and(|kind| kind != w.profile.kind) {
                            b.status = Status::MissingInput;
                        } else if b.output.total() + r.outputs.iter().map(|(_, n)| n).sum::<u32>()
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
                    Kind::Solar => {}
                    Kind::Generator => {
                        if b.fuel == 0 && b.input.get(Resource::Carbon) == 0 {
                            b.status = Status::MissingInput;
                        }
                    }
                    _ => {
                        if b.output.total() >= b.kind.capacity() {
                            b.status = Status::OutputFull;
                        } else if b.kind == Kind::UndergroundIn && b.output.total() > 0 {
                            b.status = Status::Waiting;
                        }
                    }
                }
                if matches!(
                    b.status,
                    Status::OutputFull | Status::NoPower | Status::Waiting
                ) {
                    w.stats.blocked = true;
                }
                if demand > 0 {
                    w.runtime.demands.push((p, demand));
                } else if b.status != Status::Working {
                    b.idle += 1;
                }
            }
            let demands = std::mem::take(&mut w.runtime.demands);
            crate::power::dispatch(w, &demands);
            for &(p, _d) in &demands {
                let b = w.buildings.get_mut(&p).unwrap();
                if !w.power.powered[p] {
                    b.status = Status::NoPower;
                    w.stats.blocked = true;
                    b.idle += 1;
                    continue;
                }
                b.worked += 1;
                if matches!(b.kind, Kind::Extractor | Kind::Furnace | Kind::Assembler) {
                    b.process_energy += _d as u64;
                }
                match b.kind {
                    Kind::Extractor => {
                        b.progress += 1;
                        if b.progress >= 10 {
                            b.progress = 0;
                            let deposit = w.deposits[p].as_mut().unwrap();
                            deposit.amount -= 1;
                            b.output.add(deposit.resource, 1);
                            w.produced.add(deposit.resource, 1);
                            w.stats.production_energy[deposit.resource as usize] +=
                                b.process_energy;
                            b.process_energy = 0;
                        }
                    }
                    Kind::Furnace | Kind::Assembler => {
                        let r = &self.recipes[b.recipe];
                        b.progress += if b.kind == Kind::Furnace {
                            if w.profile.kind == crate::worldgen::WorldType::Cryosphere
                                && !w.ticks.is_multiple_of(2)
                            {
                                0
                            } else {
                                w.profile.smelting
                            }
                        } else {
                            1
                        };
                        if b.progress >= r.ticks {
                            b.progress = 0;
                            for &(r, n) in &r.inputs {
                                b.input.take(r, n);
                                w.stats.consumed.add(r, n);
                            }
                            let output_items: u32 = r.outputs.iter().map(|(_, n)| *n).sum();
                            let mut remaining = b.process_energy;
                            for (index, &(resource, n)) in r.outputs.iter().enumerate() {
                                b.output.add(resource, n);
                                w.produced.add(resource, n);
                                let share = if index + 1 == r.outputs.len() {
                                    remaining
                                } else {
                                    b.process_energy * n as u64 / output_items as u64
                                };
                                w.stats.production_energy[resource as usize] += share;
                                remaining -= share;
                            }
                            b.process_energy = 0;
                        }
                    }
                    _ => {}
                }
            }
            w.runtime.demands = demands;
        }
        // Portal sends are globally ordered; arrivals never mutate an observed world.
        self.portal_positions.clear();
        for (wi, is_active) in active.iter().enumerate() {
            if *is_active
                && self.worlds[wi]
                    .ticks
                    .is_multiple_of(if wi == 3 { 5 } else { 10 })
            {
                for (&p, b) in &self.worlds[wi].buildings {
                    if b.kind == Kind::Portal && b.status == Status::Working {
                        self.portal_positions.push((wi, p));
                    }
                }
            }
        }
        for &(wi, p) in &self.portal_positions {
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
                self.worlds[wi].stats.blocked = true;
                continue;
            }
            self.worlds[wi]
                .buildings
                .get_mut(&p)
                .unwrap()
                .input
                .take(r, 1);
            self.worlds[wi].stats.exported.add(r, 1);
            self.shipments.push(Shipment {
                world: tw,
                pos: tp,
                target: id,
                resource: r,
                amount: 1,
                ready: self.ticks + self.worlds[wi].profile.transit_ticks as u64,
                source: Some(wi),
            });
        }
        self.verify_commissions(&active);
        for (i, active) in active.iter().enumerate() {
            if *active && self.worlds[i].ticks.is_multiple_of(100) {
                self.worlds[i].record_statistics(self.ticks);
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
                .take(2)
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
        if self.ticks > 1_000_000_000_000
            || self.worlds.iter().any(|w| {
                w.ticks > self.ticks
                    || w.stats.energy_used > 10_000_000_000_000_000
                    || w.stats.energy_generated > 10_000_000_000_000_000
                    || w.stats
                        .production_energy
                        .iter()
                        .any(|&n| n > 10_000_000_000_000_000)
            })
            || self.worlds.len() != 4
            || self
                .observed
                .is_some_and(|w| w >= self.worlds.len() || !self.worlds[w].unlocked)
            || self.cargo.total() > CARGO_CAPACITY
            || self.shipments.len() > 64
            || self.events.len() > 50
            || self.undo.len() > 128
            || self.blueprints.len() > 128
            || self.blueprints.iter().any(|b| b.validate().is_err())
            || self.survey > 1000
            || self.contracts.len() != 3
            || self.engineering_tasks.len() > 8
            || self.engineering_tasks.iter().any(|c| !c.valid())
            || self.contracts.iter().any(|c| !c.valid())
            || self.contracts.iter().any(|c| {
                c.world >= self.worlds.len()
                    || c.amount == 0
                    || c.amount > 500
                    || c.supplied > c.amount
                    || c.title.len() > 64
            })
        {
            return Err("Invalid universe dimensions or limits".into());
        }
        for c in self.contracts.iter().chain(self.engineering_tasks.iter()) {
            if c.checkpoint.initialized {
                let w = &self.worlds[c.world];
                if c.checkpoint.tick > w.ticks
                    || c.checkpoint.produced > w.produced.get(c.resource)
                    || c.checkpoint.energy > w.stats.production_energy[c.resource as usize]
                {
                    return Err("Invalid engineering checkpoint".into());
                }
            }
        }
        content::parse(&serde_json::to_string(&self.recipes).map_err(|e| e.to_string())?)?;
        let mut ids = std::collections::BTreeSet::new();
        for w in &self.worlds {
            if w.terrain.len() != SIZE * SIZE
                || w.deposits.len() != SIZE * SIZE
                || !w.profile.valid()
                || w.landmarks.len() > 32
                || w.landmarks.iter().any(|l| l.x >= SIZE || l.y >= SIZE)
            {
                return Err("Invalid map dimensions".into());
            }
            if w.stats.history.len() > crate::statistics::HISTORY_LIMIT
                || (!w.unlocked && !w.buildings.is_empty())
            {
                return Err("Invalid history or locked world state".into());
            }
            for (&p, b) in &w.buildings {
                if p >= SIZE * SIZE
                    || b.dir > 3
                    || b.route > 1
                    || b.priority > 2
                    || b.routing > 2
                    || b.limit == 0
                    || b.limit > 100
                    || b.interval < 5
                    || b.interval % 5 != 0
                    || b.interval > 100
                    || b.recipe >= self.recipes.len()
                    || (matches!(
                        b.kind,
                        Kind::Storage
                            | Kind::Conveyor
                            | Kind::Splitter
                            | Kind::UndergroundIn
                            | Kind::UndergroundOut
                    ) && b.input.total().saturating_add(b.output.total()) > b.kind.capacity())
                    || b.input.total() > b.kind.capacity()
                    || b.output.total() > b.kind.capacity()
                    || b.fuel > 2000
                    || b.energy > crate::power::BATTERY_CAPACITY
                    || b.process_energy > 1_000_000_000
                    || (!self.lab && matches!(b.kind, Kind::LabSource | Kind::LabSink))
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
                    && (tw >= self.worlds.len() || tp >= SIZE * SIZE)
                {
                    return Err("Invalid portal address".into());
                }
            }
        }
        for s in &self.shipments {
            if s.source
                .is_some_and(|source| source >= self.worlds.len() || source == s.world)
                || s.world >= self.worlds.len()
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
