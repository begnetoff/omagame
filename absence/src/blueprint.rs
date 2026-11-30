use crate::sim::{Building, Game, Inventory, Kind, RESOURCES, Resource, SIZE};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, fs, path::Path};

pub const MAX_ENTRIES: usize = 256;
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub recipe: Option<String>,
    pub filter: Option<Resource>,
    pub priority: u8,
    pub routing: u8,
    pub enabled: bool,
    pub mirrored: bool,
    pub limit: u32,
    pub interval: u32,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            recipe: None,
            filter: None,
            priority: 1,
            routing: 0,
            enabled: true,
            mirrored: false,
            limit: 100,
            interval: 5,
        }
    }
}
impl Settings {
    pub fn capture(b: &Building, g: &Game) -> Self {
        Self {
            recipe: if matches!(b.kind, Kind::Furnace | Kind::Assembler) {
                Some(g.recipes[b.recipe].id.clone())
            } else {
                None
            },
            filter: b.filter,
            priority: b.priority,
            routing: b.routing,
            enabled: b.enabled,
            mirrored: b.mirrored,
            limit: b.limit,
            interval: b.interval,
        }
    }
    pub fn valid(&self) -> bool {
        self.priority <= 2
            && self.routing <= 2
            && (1..=100).contains(&self.limit)
            && (5..=100).contains(&self.interval)
            && self.interval.is_multiple_of(5)
            && self.recipe.as_ref().is_none_or(|r| r.len() <= 64)
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub x: usize,
    pub y: usize,
    pub kind: Kind,
    pub dir: u8,
    pub settings: Settings,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Blueprint {
    pub version: u32,
    pub name: String,
    pub description: String,
    pub category: String,
    pub width: usize,
    pub height: usize,
    pub entries: Vec<Entry>,
}
impl Blueprint {
    pub fn validate(&self) -> Result<(), String> {
        if self.version != 1
            || self.name.trim().is_empty()
            || self.name.len() > 80
            || self.description.len() > 400
            || self.category.len() > 40
            || self.width == 0
            || self.height == 0
            || self.width > SIZE
            || self.height > SIZE
            || self.entries.is_empty()
            || self.entries.len() > MAX_ENTRIES
        {
            return Err("Invalid blueprint version, dimensions or metadata".into());
        }
        let mut occupied = BTreeSet::new();
        for e in &self.entries {
            if e.x >= self.width
                || e.y >= self.height
                || e.dir > 3
                || !e.settings.valid()
                || !occupied.insert((e.x, e.y))
            {
                return Err("Invalid or overlapping blueprint structures".into());
            }
        }
        Ok(())
    }
    pub fn cost(&self) -> Inventory {
        let mut cost = Inventory::default();
        for e in &self.entries {
            for (r, n) in e.kind.cost() {
                cost.add(r, n);
            }
        }
        cost
    }
    pub fn rotate(&mut self) {
        let h = self.height;
        for e in &mut self.entries {
            (e.x, e.y) = (h - 1 - e.y, e.x);
            e.dir = (e.dir + 1) % 4;
        }
        std::mem::swap(&mut self.width, &mut self.height);
    }
    pub fn mirror_x(&mut self) {
        for e in &mut self.entries {
            e.x = self.width - 1 - e.x;
            e.dir = match e.dir {
                0 => 2,
                2 => 0,
                d => d,
            };
            e.settings.mirrored = !e.settings.mirrored;
        }
    }
    pub fn mirror_y(&mut self) {
        for e in &mut self.entries {
            e.y = self.height - 1 - e.y;
            e.dir = match e.dir {
                1 => 3,
                3 => 1,
                d => d,
            };
            e.settings.mirrored = !e.settings.mirrored;
        }
    }
    pub fn encode(&self) -> Result<String, String> {
        self.validate()?;
        serde_json::to_string(self).map_err(|e| e.to_string())
    }
    pub fn decode(text: &str) -> Result<Self, String> {
        if text.len() > 256 * 1024 {
            return Err("Blueprint exceeds the 256 KiB limit".into());
        }
        let b: Self = serde_json::from_str(text).map_err(|e| format!("Invalid blueprint: {e}"))?;
        b.validate()?;
        Ok(b)
    }
    pub fn export(&self, path: &Path) -> Result<(), String> {
        let text = self.encode()?;
        if let Some(p) = path.parent() {
            fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        fs::write(path, text).map_err(|e| e.to_string())
    }
    pub fn import(path: &Path) -> Result<Self, String> {
        if fs::metadata(path).map_err(|e| e.to_string())?.len() > 256 * 1024 {
            return Err("Blueprint file is too large".into());
        }
        Self::decode(&fs::read_to_string(path).map_err(|e| e.to_string())?)
    }
    pub fn costs_text(&self) -> String {
        let cost = self.cost();
        RESOURCES
            .into_iter()
            .filter(|&r| cost.get(r) > 0)
            .map(|r| format!("{} {}", cost.get(r), r.name()))
            .collect::<Vec<_>>()
            .join(", ")
    }
}
pub fn capture(
    g: &Game,
    world: usize,
    a: usize,
    b: usize,
    name: String,
) -> Result<Blueprint, String> {
    if world >= g.worlds.len() || a >= SIZE * SIZE || b >= SIZE * SIZE {
        return Err("Invalid capture region".into());
    }
    let (x0, x1) = ((a % SIZE).min(b % SIZE), (a % SIZE).max(b % SIZE));
    let (y0, y1) = ((a / SIZE).min(b / SIZE), (a / SIZE).max(b / SIZE));
    let entries = g.worlds[world]
        .buildings
        .iter()
        .filter(|(_, b)| !matches!(b.kind, Kind::LabSource | Kind::LabSink))
        .filter(|(p, _)| {
            (**p % SIZE) >= x0 && (**p % SIZE) <= x1 && (**p / SIZE) >= y0 && (**p / SIZE) <= y1
        })
        .map(|(&p, building)| Entry {
            x: p % SIZE - x0,
            y: p / SIZE - y0,
            kind: building.kind,
            dir: building.dir,
            settings: Settings::capture(building, g),
        })
        .collect();
    let blueprint = Blueprint {
        version: 1,
        name,
        description: String::new(),
        category: "Personal".into(),
        width: x1 - x0 + 1,
        height: y1 - y0 + 1,
        entries,
    };
    blueprint.validate()?;
    Ok(blueprint)
}
pub fn examples() -> Vec<Blueprint> {
    let definitions = [
        (
            "Basic Smelting Line",
            vec![
                (0, 0, Kind::Extractor, 0),
                (1, 0, Kind::Conveyor, 0),
                (2, 0, Kind::Furnace, 0),
                (3, 0, Kind::Storage, 0),
                (0, 1, Kind::Generator, 0),
            ],
        ),
        (
            "Solar Power Block",
            vec![
                (0, 0, Kind::Solar, 0),
                (1, 0, Kind::Solar, 0),
                (0, 1, Kind::Solar, 0),
                (1, 1, Kind::Solar, 0),
            ],
        ),
        (
            "Filtered Distribution",
            vec![
                (0, 0, Kind::Storage, 0),
                (1, 0, Kind::Splitter, 0),
                (2, 0, Kind::Storage, 0),
                (1, 1, Kind::Storage, 1),
            ],
        ),
        (
            "Compact Assembly",
            vec![
                (0, 0, Kind::Storage, 0),
                (1, 0, Kind::Assembler, 0),
                (2, 0, Kind::Storage, 0),
                (1, 1, Kind::Storage, 3),
            ],
        ),
        (
            "Portal Logistics Hub",
            vec![
                (0, 0, Kind::Storage, 0),
                (1, 0, Kind::Portal, 0),
                (2, 0, Kind::Storage, 0),
            ],
        ),
    ];
    definitions.into_iter().map(|(name,layout)|{let width=layout.iter().map(|(x,_,_,_)|x+1).max().unwrap();let height=layout.iter().map(|(_,y,_,_)|y+1).max().unwrap();Blueprint{version:1,name:name.into(),description:"An instructional starting point. Adapt its supply, power and output to local conditions.".into(),category:"Tutorial".into(),width,height,entries:layout.into_iter().map(|(x,y,kind,dir)|Entry{x,y,kind,dir,settings:Settings{recipe:match kind{Kind::Furnace=>Some("alloy".into()),Kind::Assembler=>Some("conductors".into()),_=>None},..Settings::default()}}).collect()}}).collect()
}
#[derive(Clone, Debug)]
pub enum LibraryCommand {
    Add(Blueprint),
    Edit {
        index: usize,
        name: String,
        description: String,
        category: String,
    },
    Duplicate(usize),
    Delete(usize),
}
impl Game {
    pub fn edit_library(&mut self, command: LibraryCommand) -> Result<String, String> {
        match command {
            LibraryCommand::Add(blueprint) => {
                blueprint.validate()?;
                if self.blueprints.len() >= 128 {
                    return Err("Blueprint Library is full (128 entries)".into());
                }
                self.blueprints.push(blueprint);
            }
            LibraryCommand::Edit {
                index,
                name,
                description,
                category,
            } => {
                let mut blueprint = self
                    .blueprints
                    .get(index)
                    .cloned()
                    .ok_or("Unknown blueprint")?;
                blueprint.name = name;
                blueprint.description = description;
                blueprint.category = category;
                blueprint.validate()?;
                self.blueprints[index] = blueprint;
            }
            LibraryCommand::Duplicate(index) => {
                if self.blueprints.len() >= 128 {
                    return Err("Blueprint Library is full".into());
                }
                let mut b = self
                    .blueprints
                    .get(index)
                    .cloned()
                    .ok_or("Unknown blueprint")?;
                b.name = format!("{} copy", b.name.chars().take(70).collect::<String>());
                self.blueprints.push(b);
            }
            LibraryCommand::Delete(index) => {
                if index >= self.blueprints.len() {
                    return Err("Unknown blueprint".into());
                }
                self.blueprints.remove(index);
            }
        }
        Ok("Blueprint Library updated".into())
    }
}
