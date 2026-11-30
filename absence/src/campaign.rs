use crate::{sim::Resource, worldgen::noise};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Contract {
    pub title: String,
    pub world: usize,
    pub resource: Resource,
    pub amount: u32,
    pub supplied: u32,
}
impl Contract {
    pub fn complete(&self) -> bool {
        self.supplied >= self.amount
    }
}
pub fn contracts(seed: u64, round: u32) -> Vec<Contract> {
    let n = noise(seed ^ ((round as u64 + 1) * 0x51_67_aa));
    let first = (n % 2) as usize;
    [
        (
            "Shelter lattice",
            first,
            if n & 4 == 0 {
                Resource::Alloy
            } else {
                Resource::Conductor
            },
            30 + (n % 21) as u32,
        ),
        (
            "Archive uplink",
            1 - first,
            Resource::Circuit,
            8 + ((n >> 12) % 9) as u32,
        ),
        (
            "Relay network",
            (n >> 30) as usize % 2,
            Resource::Conductor,
            32 + ((n >> 24) % 25) as u32,
        ),
    ]
    .into_iter()
    .map(|(title, world, resource, base)| Contract {
        title: title.into(),
        world,
        resource,
        amount: base.saturating_add(round.saturating_mul(12)).min(500),
        supplied: 0,
    })
    .collect()
}
