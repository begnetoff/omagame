use crate::sim::Resource;
use serde::{Deserialize, Serialize};

pub(crate) fn noise(mut n: u64) -> u64 {
    n = n.wrapping_add(0x9e3779b97f4a7c15);
    n = (n ^ (n >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    n = (n ^ (n >> 27)).wrapping_mul(0x94d049bb133111eb);
    n ^ (n >> 31)
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorldType {
    #[default]
    Origin,
    Foundry,
    Cryosphere,
    Fracture,
}
impl WorldType {
    pub fn name(self) -> &'static str {
        match self {
            Self::Origin => "Origin",
            Self::Foundry => "Foundry",
            Self::Cryosphere => "Cryosphere",
            Self::Fracture => "Fracture",
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorldProfile {
    pub name: String,
    #[serde(default)]
    pub kind: WorldType,
    pub smelting: u32,
    pub solar: u32,
    pub richness: u32,
    pub transit_ticks: u32,
}
impl Default for WorldProfile {
    fn default() -> Self {
        Self::legacy(0)
    }
}
impl WorldProfile {
    pub fn legacy(world: usize) -> Self {
        Self {
            kind: if world == 0 {
                WorldType::Origin
            } else {
                WorldType::Foundry
            },
            name: if world == 0 {
                "Stable orbit"
            } else {
                "Furnace belt"
            }
            .into(),
            smelting: if world == 0 { 1 } else { 2 },
            solar: 4,
            richness: 100,
            transit_ticks: 10,
        }
    }
    pub fn seeded(seed: u64, world: usize) -> Self {
        if world == 2 {
            return Self {
                kind: WorldType::Cryosphere,
                name: "Cryogenic shelf".into(),
                smelting: 1,
                solar: 2,
                richness: 150,
                transit_ticks: 12,
            };
        }
        if world == 3 {
            return Self {
                kind: WorldType::Fracture,
                name: "Spatial rift".into(),
                smelting: 1,
                solar: 3,
                richness: 200,
                transit_ticks: 5,
            };
        }
        if world == 0 {
            return Self {
                solar: 3 + (noise(seed ^ 0x501a) % 3) as u32,
                ..Self::legacy(0)
            };
        }
        let (name, smelting, solar, richness, transit_ticks) = match noise(seed ^ 0xa11ce) % 4 {
            0 => ("Furnace belt", 2, 3, 120, 10),
            1 => ("Red giant", 3, 2, 75, 20),
            2 => ("Crystal shelf", 1, 5, 150, 8),
            _ => ("Quiet orbit", 2, 6, 85, 15),
        };
        Self {
            kind: WorldType::Foundry,
            name: name.into(),
            smelting,
            solar,
            richness,
            transit_ticks,
        }
    }
    pub fn valid(&self) -> bool {
        self.name.len() <= 32
            && (1..=3).contains(&self.smelting)
            && (2..=6).contains(&self.solar)
            && (50..=200).contains(&self.richness)
            && (5..=30).contains(&self.transit_ticks)
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Landmark {
    pub x: usize,
    pub y: usize,
    pub resource: Resource,
}
pub fn patches(seed: u64) -> Vec<Landmark> {
    let mut result = vec![Landmark {
        x: 26,
        y: 29,
        resource: Resource::Ferrite,
    }];
    for (index, resource) in [
        Resource::Silicate,
        Resource::Carbon,
        Resource::Crystal,
        Resource::Ferrite,
        Resource::Carbon,
        Resource::Silicate,
    ]
    .into_iter()
    .enumerate()
    {
        let available = |&(x, y): &(usize, usize)| {
            result
                .iter()
                .all(|p| p.x.abs_diff(x).pow(2) + p.y.abs_diff(y).pow(2) >= 81)
        };
        let random = (0..1024)
            .map(|attempt| {
                let n = noise(seed ^ ((index as u64 + 1) * 0xace5) ^ attempt);
                (7 + (n % 50) as usize, 7 + ((n >> 24) % 50) as usize)
            })
            .find(available);
        // A deterministic exhaustive fallback keeps required resource types reachable.
        let location = random.or_else(|| {
            (7..57)
                .flat_map(|y| (7..57).map(move |x| (x, y)))
                .find(available)
        });
        let (x, y) = location.expect("Seven separated patches fit on a 64x64 starter map");
        result.push(Landmark { x, y, resource });
    }
    result
}
