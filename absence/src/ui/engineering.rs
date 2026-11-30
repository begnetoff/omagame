use super::*;
use absence::blueprint::{self, Blueprint, LibraryCommand, Settings};
#[derive(Default)]
pub(super) struct DesignUi {
    pub selection: Option<(usize, usize)>,
    pub armed: bool,
    pub drag: Option<usize>,
    pub preview: Option<Blueprint>,
    pub copied: Option<Settings>,
    pub index: usize,
    pub search: String,
    pub name: String,
    pub description: String,
    pub category: String,
    pub file: String,
    pub focus: u8,
    pub catalog_category: u8,
    pub favorites: Vec<Kind>,
}
fn field(font: &Font, title: &str, value: &mut String, r: Rect, focus: &mut u8, id: u8) {
    label(font, title, r.x, r.y - 8.);
    draw_rectangle(r.x, r.y, r.w, r.h, BG);
    box_border(r, if *focus == id { TEAL } else { EDGE });
    let shown: String = value
        .chars()
        .rev()
        .take((r.w / 8.) as usize - 2)
        .collect::<String>()
        .chars()
        .rev()
        .collect();
    text(font, &shown, r.x + 10., r.y + 22., 13, INK);
    if r.contains(mouse()) && is_mouse_button_pressed(MouseButton::Left) {
        *focus = id;
    }
    if *focus == id {
        while let Some(c) = get_char_pressed() {
            if !c.is_control() && value.len() < 390 {
                value.push(c);
            }
        }
        if is_key_pressed(KeyCode::Backspace) {
            value.pop();
        }
    }
}
impl App {
    pub(super) fn selection_positions(&self) -> Vec<usize> {
        let Some(w) = self.game.observed else {
            return vec![];
        };
        if let Some((a, b)) = self.design.selection {
            let (x0, x1) = ((a % SIZE).min(b % SIZE), (a % SIZE).max(b % SIZE));
            let (y0, y1) = ((a / SIZE).min(b / SIZE), (a / SIZE).max(b / SIZE));
            self.game.worlds[w]
                .buildings
                .keys()
                .copied()
                .filter(|p| p % SIZE >= x0 && p % SIZE <= x1 && p / SIZE >= y0 && p / SIZE <= y1)
                .collect()
        } else {
            self.selected.into_iter().collect()
        }
    }
    pub(super) fn blueprint_panel(&mut self) {
        label(
            &self.font,
            "BLUEPRINT LIBRARY / CONFIGURATION ONLY",
            250.,
            148.,
        );
        text(
            &self.font,
            "Build once. Think in systems.",
            250.,
            198.,
            28,
            INK,
        );
        field(
            &self.font,
            "SEARCH NAME OR CATEGORY",
            &mut self.design.search,
            Rect::new(250., 238., 310., 34.),
            &mut self.design.focus,
            1,
        );
        let search = self.design.search.to_lowercase();
        let entries: Vec<(usize, String)> = self
            .game
            .blueprints
            .iter()
            .enumerate()
            .filter(|(_, b)| {
                format!("{} {}", b.name, b.category)
                    .to_lowercase()
                    .contains(&search)
            })
            .map(|(i, b)| (i, b.name.clone()))
            .collect();
        let selected_position = entries
            .iter()
            .position(|(i, _)| *i == self.design.index)
            .unwrap_or(0);
        let page = selected_position / 8;
        for (row, (index, name)) in entries.iter().skip(page * 8).take(8).enumerate() {
            if button(
                &self.font,
                name,
                Rect::new(250., 291. + row as f32 * 39., 310., 32.),
                self.design.index == *index,
            ) {
                self.design.index = *index;
                self.design.name = self.game.blueprints[*index].name.clone();
                self.design.description = self.game.blueprints[*index].description.clone();
                self.design.category = self.game.blueprints[*index].category.clone();
            }
        }
        if button(&self.font, "<", Rect::new(250., 617., 45., 28.), false) && page > 0 {
            self.design.index = entries[(page - 1) * 8].0;
        }
        if button(&self.font, ">", Rect::new(515., 617., 45., 28.), false)
            && entries.len() > (page + 1) * 8
        {
            self.design.index = entries[(page + 1) * 8].0;
        }
        if let Some(b) = self.game.blueprints.get(self.design.index).cloned() {
            if self.design.name.is_empty() {
                self.design.name = b.name.clone();
                self.design.description = b.description.clone();
                self.design.category = b.category.clone();
            }
            label(
                &self.font,
                &format!(
                    "{} x {} / {} STRUCTURES",
                    b.width,
                    b.height,
                    b.entries.len()
                ),
                594.,
                245.,
            );
            field(
                &self.font,
                "NAME",
                &mut self.design.name,
                Rect::new(594., 271., 578., 34.),
                &mut self.design.focus,
                2,
            );
            field(
                &self.font,
                "DESCRIPTION",
                &mut self.design.description,
                Rect::new(594., 337., 578., 34.),
                &mut self.design.focus,
                3,
            );
            field(
                &self.font,
                "CATEGORY",
                &mut self.design.category,
                Rect::new(594., 403., 280., 34.),
                &mut self.design.focus,
                4,
            );
            if button(
                &self.font,
                "SAVE METADATA",
                Rect::new(892., 403., 280., 34.),
                false,
            ) {
                self.cmd(Command::Library(LibraryCommand::Edit {
                    index: self.design.index,
                    name: self.design.name.clone(),
                    description: self.design.description.clone(),
                    category: self.design.category.clone(),
                }));
            }
            wrapped(
                &self.font,
                &format!("COST: {}", b.costs_text()),
                594.,
                473.,
                578.,
                13,
                AMBER,
            );
            if button(
                &self.font,
                "PLACE / PREVIEW",
                Rect::new(594., 530., 280., 38.),
                true,
            ) {
                self.design.preview = Some(b);
                self.overlay = Overlay::None;
                self.tool = None;
                self.demolish = false;
                self.design.selection = None;
                self.message(
                    "Preview: R rotate, H/V mirror, click to place, right click to cancel",
                );
            }
            if button(
                &self.font,
                "DUPLICATE",
                Rect::new(892., 530., 132., 38.),
                false,
            ) {
                self.cmd(Command::Library(LibraryCommand::Duplicate(
                    self.design.index,
                )));
            }
            if button(
                &self.font,
                "DELETE",
                Rect::new(1036., 530., 136., 38.),
                false,
            ) {
                self.cmd(Command::Library(LibraryCommand::Delete(self.design.index)));
                self.design.index = self
                    .design
                    .index
                    .min(self.game.blueprints.len().saturating_sub(1));
                self.design.name.clear();
            }
            field(
                &self.font,
                "IMPORT / EXPORT FILE PATH",
                &mut self.design.file,
                Rect::new(594., 605., 578., 34.),
                &mut self.design.focus,
                5,
            );
            if button(
                &self.font,
                "IMPORT FILE",
                Rect::new(594., 658., 280., 34.),
                false,
            ) {
                match Blueprint::import(std::path::Path::new(&self.design.file)) {
                    Ok(b) => self.cmd(Command::Library(LibraryCommand::Add(b))),
                    Err(e) => self.message(e),
                }
            }
            if button(
                &self.font,
                "EXPORT SELECTED",
                Rect::new(892., 658., 280., 34.),
                false,
            ) {
                let result = self.game.blueprints[self.design.index]
                    .export(std::path::Path::new(&self.design.file));
                self.message(match result {
                    Ok(()) => "Blueprint exported".into(),
                    Err(e) => e,
                });
            }
        }
        if self.game.blueprints.is_empty() {
            field(
                &self.font,
                "IMPORT FILE PATH",
                &mut self.design.file,
                Rect::new(594., 605., 578., 34.),
                &mut self.design.focus,
                5,
            );
            if button(
                &self.font,
                "IMPORT FILE",
                Rect::new(594., 658., 280., 34.),
                false,
            ) {
                match Blueprint::import(std::path::Path::new(&self.design.file)) {
                    Ok(b) => self.cmd(Command::Library(LibraryCommand::Add(b))),
                    Err(e) => self.message(e),
                }
            }
        }
        if button(
            &self.font,
            "CAPTURE SELECTION",
            Rect::new(250., 665., 310., 34.),
            false,
        ) {
            self.capture_selection();
        }
    }
    pub(super) fn capture_selection(&mut self) {
        let Some(w) = self.game.observed else {
            self.message("Observe a world to capture a blueprint");
            return;
        };
        let region = self
            .design
            .selection
            .or_else(|| self.selected.map(|p| (p, p)));
        if let Some((a, b)) = region {
            match blueprint::capture(
                &self.game,
                w,
                a,
                b,
                format!("Module {}", self.game.blueprints.len() + 1),
            ) {
                Ok(b) => {
                    self.cmd(Command::Library(LibraryCommand::Add(b)));
                    self.design.index = self.game.blueprints.len().saturating_sub(1);
                    self.design.name.clear();
                    self.overlay = Overlay::Blueprints;
                }
                Err(e) => self.message(e),
            }
        } else {
            self.overlay = Overlay::None;
            self.design.armed = true;
            self.message("Drag a rectangle on the map, then press Ctrl+C to capture");
        }
    }
    pub(super) fn catalog_panel(&mut self) {
        label(&self.font, "CONSTRUCTION / SEARCH & FAVORITES", 250., 148.);
        text(&self.font, "Choose the next tool.", 250., 198., 28, INK);
        field(
            &self.font,
            "SEARCH STRUCTURES",
            &mut self.design.search,
            Rect::new(250., 238., 480., 34.),
            &mut self.design.focus,
            1,
        );
        for (i, name) in ["All", "Production", "Logistics", "Power", "Favorites"]
            .into_iter()
            .enumerate()
        {
            if button(
                &self.font,
                name,
                Rect::new(250. + i as f32 * 186., 294., 172., 31.),
                self.design.catalog_category == i as u8,
            ) {
                self.design.catalog_category = i as u8;
            }
        }
        let query = self.design.search.to_lowercase();
        let kinds: Vec<Kind> = KINDS
            .into_iter()
            .filter(|k| k.name().to_lowercase().contains(&query))
            .filter(|k| match self.design.catalog_category {
                1 => matches!(k, Kind::Extractor | Kind::Furnace | Kind::Assembler),
                2 => matches!(
                    k,
                    Kind::Conveyor | Kind::Splitter | Kind::Storage | Kind::Portal
                ),
                3 => matches!(k, Kind::Generator | Kind::Solar),
                4 => self.design.favorites.contains(k),
                _ => true,
            })
            .collect();
        for (i, k) in kinds.into_iter().take(15).enumerate() {
            let x = 250. + (i % 3) as f32 * 314.;
            let y = 348. + (i / 3) as f32 * 72.;
            if button(
                &self.font,
                k.name(),
                Rect::new(x, y, 248., 36.),
                self.tool == Some(k),
            ) {
                self.tool = Some(k);
                self.design.copied = None;
                self.design.preview = None;
                self.overlay = Overlay::None;
            }
            if button(
                &self.font,
                "*",
                Rect::new(x + 256., y, 38., 36.),
                self.design.favorites.contains(&k),
            ) {
                if let Some(p) = self.design.favorites.iter().position(|f| *f == k) {
                    self.design.favorites.remove(p);
                } else {
                    self.design.favorites.push(k);
                }
            }
            let cost = k
                .cost()
                .into_iter()
                .map(|(r, n)| format!("{n} {}", r.name()))
                .collect::<Vec<_>>()
                .join(" + ");
            label(&self.font, &cost, x, y + 54.);
        }
    }
    pub(super) fn construction_overlay(&self, origin: Vec2) {
        if let Some((a, b)) = self.design.selection {
            let x = (a % SIZE).min(b % SIZE);
            let y = (a / SIZE).min(b / SIZE);
            let width = (a % SIZE).abs_diff(b % SIZE) + 1;
            let height = (a / SIZE).abs_diff(b / SIZE) + 1;
            let pos = origin + vec2(x as f32, y as f32) * self.zoom;
            if MAP.contains(pos)
                && MAP.contains(pos + vec2(width as f32, height as f32) * self.zoom)
            {
                box_border(
                    Rect::new(
                        pos.x,
                        pos.y,
                        width as f32 * self.zoom,
                        height as f32 * self.zoom,
                    ),
                    TEAL,
                );
            }
        }
        if let (Some(w), Some(p), Some(b)) = (
            self.game.observed,
            self.tile(),
            self.design.preview.as_ref(),
        ) {
            for e in &b.entries {
                let x = p % SIZE + e.x;
                let y = p / SIZE + e.y;
                let q = y * SIZE + x;
                let pos = origin + vec2(x as f32, y as f32) * self.zoom;
                if x >= SIZE
                    || y >= SIZE
                    || !MAP.contains(pos)
                    || !MAP.contains(pos + Vec2::splat(self.zoom))
                {
                    continue;
                }
                let blocked = self.game.worlds[w].buildings.contains_key(&q)
                    || (e.kind == Kind::Extractor && self.game.worlds[w].deposits[q].is_none());
                let color = if blocked { AMBER } else { TEAL };
                box_border(Rect::new(pos.x, pos.y, self.zoom, self.zoom), color);
                icon(
                    e.kind,
                    pos + Vec2::splat(self.zoom / 2.),
                    self.zoom * 0.8,
                    color,
                    e.dir,
                );
            }
        }
    }
}
