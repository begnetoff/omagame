use crate::{
    blueprint::{Blueprint, Settings},
    sim::*,
};
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UndoBatch {
    pub world: usize,
    pub placements: Vec<(usize, u64)>,
}
impl Game {
    pub fn configure(&mut self, w: usize, p: usize, settings: Settings) -> Result<String, String> {
        self.editable(w, p)?;
        if !settings.valid() {
            return Err("Invalid building settings".into());
        }
        let b = self.worlds[w]
            .buildings
            .get(&p)
            .ok_or("Select a structure")?;
        let recipe = if let Some(ref id) = settings.recipe {
            let index = self
                .recipes
                .iter()
                .position(|r| &r.id == id)
                .ok_or("Unknown recipe in settings")?;
            let r = &self.recipes[index];
            if r.machine != b.kind
                || r.research && !self.electronics
                || r.world
                    .is_some_and(|kind| kind != self.worlds[w].profile.kind)
                || r.branch.is_some_and(|branch| !self.research.has(branch))
            {
                return Err("Recipe is incompatible or not discovered".into());
            }
            Some(index)
        } else {
            None
        };
        let topology_change =
            b.enabled != settings.enabled && matches!(b.kind, Kind::PowerPole | Kind::PowerSwitch);
        let b = self.worlds[w].buildings.get_mut(&p).unwrap();
        if let Some(r) = recipe
            && b.recipe != r
        {
            b.recipe = r;
            b.progress = 0;
        }
        b.filter = settings.filter;
        b.priority = settings.priority;
        b.routing = settings.routing;
        b.enabled = settings.enabled;
        b.mirrored = settings.mirrored;
        b.limit = settings.limit;
        b.interval = settings.interval;
        if topology_change {
            self.worlds[w].power.dirty = true;
        }
        Ok("Building settings applied".into())
    }
    pub fn place_blueprint(
        &mut self,
        w: usize,
        origin: usize,
        blueprint: &Blueprint,
    ) -> Result<String, String> {
        blueprint.validate()?;
        self.editable(w, origin)?;
        if origin % SIZE + blueprint.width > SIZE || origin / SIZE + blueprint.height > SIZE {
            return Err("Blueprint extends beyond the map".into());
        }
        let mut draft = self.clone();
        let mut placements = vec![];
        for e in &blueprint.entries {
            let p = origin + e.y * SIZE + e.x;
            draft.command(Command::Build {
                world: w,
                pos: p,
                kind: e.kind,
                dir: e.dir,
            })?;
            draft.configure(w, p, e.settings.clone())?;
            placements.push((p, draft.worlds[w].buildings[&p].id));
        }
        draft.undo = self.undo.clone();
        draft.undo.push(UndoBatch {
            world: w,
            placements,
        });
        if draft.undo.len() > 128 {
            draft.undo.remove(0);
        }
        *self = draft;
        Ok(format!(
            "Placed {} structures atomically",
            blueprint.entries.len()
        ))
    }
    pub fn demolish_area(&mut self, w: usize, positions: &[usize]) -> Result<String, String> {
        if positions.is_empty() || positions.len() > 256 {
            return Err("Select 1 to 256 structures".into());
        }
        let mut draft = self.clone();
        for &p in positions {
            draft.command(Command::Demolish { world: w, pos: p })?;
        }
        *self = draft;
        Ok(format!("Dismantled {} structures", positions.len()))
    }
    pub fn undo_construction(&mut self) -> Result<String, String> {
        let batch = self.undo.last().cloned().ok_or("Nothing to undo")?;
        let w = batch.world;
        let mut draft = self.clone();
        for (p, id) in batch.placements {
            draft.editable(w, p)?;
            let b = draft.worlds[w]
                .buildings
                .get(&p)
                .ok_or("An undo structure no longer exists")?;
            if b.id != id
                || b.built_at != draft.worlds[w].ticks
                || b.input.total() + b.output.total() > 0
                || b.fuel > 0
                || b.energy > 0
            {
                return Err("Cannot undo after simulation or loading. Dismantle instead.".into());
            }
            draft.command(Command::Demolish { world: w, pos: p })?;
        }
        draft.undo.pop();
        *self = draft;
        Ok("Construction operation undone".into())
    }
    pub fn rotate_area(&mut self, w: usize, positions: &[usize]) -> Result<String, String> {
        let mut draft = self.clone();
        if positions.is_empty() || positions.len() > 256 {
            return Err("Select 1 to 256 structures".into());
        }
        for &p in positions {
            draft.command(Command::Rotate { world: w, pos: p })?;
        }
        *self = draft;
        Ok("Selection outputs rotated".into())
    }
    pub fn replace_logistics(&mut self, w: usize, p: usize, kind: Kind) -> Result<String, String> {
        self.editable(w, p)?;
        let b = self.worlds[w]
            .buildings
            .get(&p)
            .ok_or("Select a logistics structure")?;
        if !matches!(b.kind, Kind::Conveyor | Kind::Splitter | Kind::Storage)
            || !matches!(kind, Kind::Conveyor | Kind::Splitter | Kind::Storage)
        {
            return Err("Quick replacement supports Conveyors, Splitters and Storage".into());
        }
        if b.input.total() + b.output.total() > kind.capacity() {
            return Err("Replacement cannot hold the existing stock".into());
        }
        let mut cargo = self.cargo.clone();
        for (r, n) in b.kind.cost() {
            cargo.add(r, n);
        }
        let cost = kind.cost();
        if !cargo.has(&cost) {
            return Err("Not enough replacement materials".into());
        }
        for (r, n) in cost {
            cargo.take(r, n);
        }
        if cargo.total() > CARGO_CAPACITY {
            return Err("Cargo cannot hold the refunded materials".into());
        }
        self.cargo = cargo;
        self.worlds[w].buildings.get_mut(&p).unwrap().kind = kind;
        self.worlds[w].power.dirty = true;
        Ok("Compatible logistics structure replaced".into())
    }
}
