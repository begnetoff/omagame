use crate::sim::Game;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};
const VERSION: u32 = 3;
const MAX_SAVE_BYTES: usize = 16 * 1024 * 1024;
#[derive(Serialize, Deserialize)]
struct Envelope {
    version: u32,
    checksum: String,
    payload: String,
}
fn checksum(data: &[u8]) -> String {
    let mut h = 0xcbf29ce484222325u64;
    for b in data {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}
pub fn data_dir() -> PathBuf {
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".local/share")
        })
        .join("absence/saves")
}
pub fn slot_path(slot: u8) -> PathBuf {
    data_dir().join(format!("universe-{}.json", slot.clamp(1, 3)))
}
pub fn decode(bytes: &[u8]) -> Result<Game, String> {
    if bytes.len() > MAX_SAVE_BYTES {
        return Err("Save exceeds the 16 MiB safety limit".into());
    }
    let e: Envelope =
        serde_json::from_slice(bytes).map_err(|e| format!("Save envelope is damaged: {e}"))?;
    if !(1..=VERSION).contains(&e.version) {
        return Err(format!(
            "Unsupported save version {} (expected {VERSION})",
            e.version
        ));
    }
    if checksum(e.payload.as_bytes()) != e.checksum {
        return Err("Save checksum mismatch".into());
    }
    let mut value: serde_json::Value =
        serde_json::from_str(&e.payload).map_err(|e| format!("Save data is damaged: {e}"))?;
    if e.version < 3
        && let Some(undo) = value.get_mut("undo").and_then(|u| u.as_array_mut())
    {
        for action in undo.iter_mut() {
            if let Some(parts) = action.as_array()
                && parts.len() == 3
            {
                *action = serde_json::json!({"world":parts[0],"placements":[[parts[1],parts[2]]]});
            }
        }
        if undo.len() > 128 {
            undo.drain(..undo.len() - 128);
        }
    }
    let mut g: Game =
        serde_json::from_value(value).map_err(|e| format!("Save data is damaged: {e}"))?;
    if e.version == 1 {
        for (index, world) in g.worlds.iter_mut().enumerate() {
            world.profile = crate::worldgen::WorldProfile::legacy(index);
            world.landmarks = [
                (26, 29, crate::sim::Resource::Ferrite),
                (37, 27, crate::sim::Resource::Silicate),
                (28, 38, crate::sim::Resource::Carbon),
                (42, 39, crate::sim::Resource::Crystal),
            ]
            .into_iter()
            .map(|(x, y, resource)| crate::worldgen::Landmark { x, y, resource })
            .collect();
        }
        g.contracts = crate::campaign::contracts(g.seed, 0);
        g.survey = 0;
        for recipe in crate::content::builtin() {
            if !g.recipes.iter().any(|r| r.id == recipe.id) {
                g.recipes.push(recipe);
            }
        }
    }
    if e.version < 3 {
        for (i, w) in g.worlds.iter_mut().enumerate() {
            w.profile.kind = match i {
                0 => crate::worldgen::WorldType::Origin,
                1 => crate::worldgen::WorldType::Foundry,
                2 => crate::worldgen::WorldType::Cryosphere,
                _ => crate::worldgen::WorldType::Fracture,
            };
        }
        while g.worlds.len() < 4 {
            let i = g.worlds.len();
            g.worlds.push(crate::sim::World::generate(
                g.seed ^ (0x5eeed * i as u64),
                i,
            ));
        }
        for recipe in crate::content::builtin() {
            if !g.recipes.iter().any(|r| r.id == recipe.id) {
                g.recipes.push(recipe);
            }
        }
    }
    for w in &mut g.worlds {
        for b in w.buildings.values_mut() {
            if b.process_energy == 0 && b.progress > 0 {
                b.process_energy = if b.kind == crate::sim::Kind::Extractor {
                    b.progress as u64 * 2
                } else if matches!(
                    b.kind,
                    crate::sim::Kind::Furnace | crate::sim::Kind::Assembler
                ) {
                    let factor = if b.kind == crate::sim::Kind::Furnace {
                        w.profile.smelting
                    } else {
                        1
                    };
                    b.progress.div_ceil(factor.max(1)) as u64
                        * g.recipes
                            .get(b.recipe)
                            .ok_or("Invalid saved recipe index")?
                            .power as u64
                } else {
                    0
                };
            }
        }
    }
    if g.engineering_tasks.is_empty() {
        g.engineering_tasks = crate::campaign::engineering_tasks(g.seed);
    }
    g.validate()?;
    Ok(g)
}
fn read(path: &Path) -> Result<Game, String> {
    let meta = fs::metadata(path).map_err(|e| e.to_string())?;
    if meta.len() > MAX_SAVE_BYTES as u64 {
        return Err("Save is too large".into());
    }
    decode(&fs::read(path).map_err(|e| e.to_string())?)
}
pub fn load(path: &Path) -> Result<(Game, bool), String> {
    match read(path) {
        Ok(g) => Ok((g, false)),
        Err(e) => read(&path.with_extension("bak"))
            .map(|g| (g, true))
            .map_err(|b| format!("Cannot load save: {e}. Backup: {b}")),
    }
}
fn atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    let result = (|| {
        let mut f = fs::File::create(&tmp).map_err(|e| e.to_string())?;
        f.write_all(bytes).map_err(|e| e.to_string())?;
        f.sync_all().map_err(|e| e.to_string())?;
        fs::rename(&tmp, path).map_err(|e| e.to_string())?;
        if let Some(parent) = path.parent() {
            fs::File::open(parent)
                .and_then(|f| f.sync_all())
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}
pub fn save(game: &Game, path: &Path) -> Result<(), String> {
    if game.lab {
        return Err(
            "Laboratory state cannot be written into campaign slots. Export blueprints instead."
                .into(),
        );
    }
    game.validate()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let payload = serde_json::to_string(game).map_err(|e| e.to_string())?;
    let bytes = serde_json::to_vec(&Envelope {
        version: VERSION,
        checksum: checksum(payload.as_bytes()),
        payload,
    })
    .map_err(|e| e.to_string())?;
    if bytes.len() > MAX_SAVE_BYTES {
        return Err("Save exceeds 16 MiB. Export and remove unused Blueprints before saving; the previous save has been preserved.".into());
    }
    if read(path).is_ok() {
        atomic(
            &path.with_extension("bak"),
            &fs::read(path).map_err(|e| e.to_string())?,
        )?;
    }
    atomic(path, &bytes)
}
