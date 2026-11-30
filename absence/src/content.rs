use crate::sim::{Kind, Resource};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Recipe {
    pub id: String,
    pub name: String,
    pub machine: Kind,
    pub inputs: Vec<(Resource, u32)>,
    pub outputs: Vec<(Resource, u32)>,
    pub ticks: u32,
    pub power: u32,
    pub research: bool,
    #[serde(default)]
    pub world: Option<crate::worldgen::WorldType>,
    #[serde(default)]
    pub branch: Option<crate::technology::Branch>,
}

pub fn parse(source: &str) -> Result<Vec<Recipe>, String> {
    let recipes: Vec<Recipe> =
        serde_json::from_str(source).map_err(|e| format!("Invalid recipes: {e}"))?;
    let mut ids = BTreeSet::new();
    for r in &recipes {
        if r.id.is_empty()
            || !ids.insert(&r.id)
            || r.ticks == 0
            || r.ticks > 100_000
            || r.power == 0
            || r.power > 1000
            || r.inputs.is_empty()
            || r.outputs.is_empty()
            || !matches!(r.machine, Kind::Furnace | Kind::Assembler)
            || r.inputs
                .iter()
                .chain(&r.outputs)
                .any(|(_, n)| *n == 0 || *n > 24)
            || r.inputs.iter().map(|(_, n)| n).sum::<u32>() > 24
            || r.outputs.iter().map(|(_, n)| n).sum::<u32>() > 24
        {
            return Err(format!("Invalid definition for recipe '{}'", r.id));
        }
        for items in [&r.inputs, &r.outputs] {
            let mut resources = BTreeSet::new();
            if items
                .iter()
                .any(|(resource, _)| !resources.insert(resource))
            {
                return Err(format!("Duplicate resource in '{}'", r.id));
            }
        }
    }
    if !["alloy", "conductors", "circuits"]
        .iter()
        .all(|id| ids.contains(&id.to_string()))
    {
        return Err("Required starting recipes are missing".into());
    }
    for (id, machine) in [
        ("alloy", Kind::Furnace),
        ("conductors", Kind::Assembler),
        ("circuits", Kind::Assembler),
    ] {
        if recipes
            .iter()
            .find(|r| r.id == id)
            .is_none_or(|r| r.machine != machine)
        {
            return Err(format!("Invalid default machine for '{id}'"));
        }
    }
    Ok(recipes)
}
pub fn builtin() -> Vec<Recipe> {
    parse(include_str!("../content/recipes.json")).expect("Bundled recipes must be valid")
}
