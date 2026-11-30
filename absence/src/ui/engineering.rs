use super::*;
use absence::blueprint::{self, Blueprint, LibraryCommand, Settings};
#[derive(Default)]
pub(super) struct DesignUi {
    pub selection: Option<(usize, usize)>,
    pub armed: bool,
    pub drag: Option<usize>,
    pub preview: Option<Blueprint>,
    pub copied: Option<Settings>,
    pub layer: u8,
    pub commission_tab: u8,
    pub guide_page: usize,
    pub commission_page: usize,
    pub overview_world: usize,
    pub stats_world: Option<usize>,
    pub stats_horizon: u64,
    pub index: usize,
    pub search: String,
    pub name: String,
    pub description: String,
    pub category: String,
    pub file: String,
    pub focus: u8,
    pub lab_result: Option<absence::lab::Experiment>,
    pub lab_a: Option<absence::lab::Experiment>,
    pub lab_b: Option<absence::lab::Experiment>,
    pub lab_remaining: u32,
    pub lab_world: usize,
    pub lab_until_block: bool,
    pub lab_from_title: bool,
    pub catalog_page: usize,
    pub power_page: usize,
    pub catalog_category: u8,
    pub favorites: Vec<Kind>,
}
fn field(font: &Font, title: &str, value: &mut String, r: Rect, focus: &mut u8, id: u8) {
    label(font, title, r.x, r.y - 8.);
    draw_rectangle(r.x, r.y, r.w, r.h, bg());
    box_border(r, if *focus == id { accent() } else { edge() });
    let shown: String = value
        .chars()
        .rev()
        .take((r.w / 8.) as usize - 2)
        .collect::<String>()
        .chars()
        .rev()
        .collect();
    text_raw(font, &shown, r.x + 10., r.y + 22., 13, ink());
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
            ink(),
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
                    || format!("{} {}", loc::tr(&b.name), loc::tr(&b.category))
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
                &format!("COST: {}", stock_text(&b.cost())),
                594.,
                473.,
                578.,
                13,
                amber(),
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
        text(&self.font, "Choose the next tool.", 250., 198., 28, ink());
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
            .filter(|k| self.game.lab || !matches!(k, Kind::LabSource | Kind::LabSink))
            .filter(|k| {
                k.name().to_lowercase().contains(&query)
                    || loc::tr(k.name()).to_lowercase().contains(&query)
            })
            .filter(|k| match self.design.catalog_category {
                1 => matches!(k, Kind::Extractor | Kind::Furnace | Kind::Assembler),
                2 => matches!(
                    k,
                    Kind::Conveyor
                        | Kind::Splitter
                        | Kind::Storage
                        | Kind::Portal
                        | Kind::UndergroundIn
                        | Kind::UndergroundOut
                ),
                3 => matches!(
                    k,
                    Kind::Generator
                        | Kind::Solar
                        | Kind::PowerPole
                        | Kind::Battery
                        | Kind::PowerSwitch
                ),
                4 => self.design.favorites.contains(k),
                _ => true,
            })
            .collect();
        let count = kinds.len();
        let start = (self.design.catalog_page * 12).min(count.saturating_sub(1) / 12 * 12);
        for (i, k) in kinds.into_iter().skip(start).take(12).enumerate() {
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
                self.preferences.favorites = self.design.favorites.clone();
                self.save_preferences();
            }
            if Rect::new(x, y, 294., 60.).contains(mouse()) {
                draw_rectangle(245., 712., 944., 38., bg());
                wrapped(&self.font, k.description(), 252., 727., 920., 11, accent());
            }
            let cost = k
                .cost()
                .into_iter()
                .map(|(r, n)| format!("{n} {}", loc::tr(r.name())))
                .collect::<Vec<_>>()
                .join(" + ");
            label(&self.font, &cost, x, y + 54.);
        }
        if button(
            &self.font,
            "PREVIOUS",
            Rect::new(250., 668., 220., 30.),
            false,
        ) {
            self.design.catalog_page = self.design.catalog_page.saturating_sub(1);
        }
        if button(&self.font, "NEXT", Rect::new(490., 668., 220., 30.), false)
            && (self.design.catalog_page + 1) * 12 < count
        {
            self.design.catalog_page += 1;
        }
    }
    pub(super) fn configuration_panel(&mut self) {
        label(&self.font, "STRUCTURE / FLOW & PRIORITIES", 250., 148.);
        let (Some(w), Some(p)) = (self.game.observed, self.selected) else {
            self.message("Select a structure first");
            self.overlay = Overlay::None;
            return;
        };
        let Some(b) = self.game.worlds[w].buildings.get(&p).cloned() else {
            return;
        };
        text(&self.font, b.kind.name(), 250., 200., 28, ink());
        let mut settings = Settings::capture(&b, &self.game);
        let mut changed = false;
        if button(
            &self.font,
            if b.enabled { "ENABLED" } else { "DISABLED" },
            Rect::new(250., 245., 280., 38.),
            b.enabled,
        ) {
            settings.enabled = !b.enabled;
            changed = true;
        }
        if matches!(
            b.kind,
            Kind::Extractor | Kind::Furnace | Kind::Assembler | Kind::Portal
        ) {
            label(&self.font, "POWER PRIORITY / HIGH FIRST", 250., 325.);
            for (i, name) in ["Low", "Normal", "High"].into_iter().enumerate() {
                if button(
                    &self.font,
                    name,
                    Rect::new(250. + i as f32 * 145., 345., 132., 34.),
                    b.priority == i as u8,
                ) {
                    settings.priority = i as u8;
                    changed = true;
                }
            }
        }
        if matches!(
            b.kind,
            Kind::LabSource
                | Kind::LabSink
                | Kind::Splitter
                | Kind::Storage
                | Kind::Conveyor
                | Kind::Portal
                | Kind::UndergroundIn
                | Kind::UndergroundOut
        ) {
            if button(
                &self.font,
                &format!(
                    "{}: {}",
                    loc::tr(if b.kind == Kind::LabSource {
                        "SOURCE MATERIAL"
                    } else {
                        "RESOURCE FILTER"
                    }),
                    loc::tr(b.filter.map_or("ALL", |r| r.name()))
                ),
                Rect::new(250., 420., 430., 38.),
                false,
            ) {
                settings.filter = b.filter.map_or(Some(RESOURCES[0]), |r| {
                    RESOURCES.get(r as usize + 1).copied()
                });
                if b.kind == Kind::LabSource && settings.filter.is_none() {
                    settings.filter = Some(Resource::Ferrite);
                }
                changed = true;
            }
            if b.kind != Kind::LabSource
                && button(
                    &self.font,
                    &format!("INPUT LIMIT: {}", b.limit),
                    Rect::new(250., 474., 430., 38.),
                    false,
                )
            {
                settings.limit = match b.limit {
                    5 => 10,
                    10 => 25,
                    25 => 100,
                    _ => 5,
                };
                changed = true;
            }
            if button(
                &self.font,
                &format!("DISPATCH EVERY {} TICKS", b.interval),
                Rect::new(250., 528., 430., 38.),
                false,
            ) {
                settings.interval = match b.interval {
                    5 => 10,
                    10 => 20,
                    20 => 50,
                    _ => {
                        if b.kind == Kind::LabSource {
                            10
                        } else {
                            5
                        }
                    }
                };
                changed = true;
            }
        }
        if matches!(b.kind, Kind::Furnace | Kind::Assembler) {
            label(&self.font, "RECIPES / WORLD REQUIREMENTS APPLY", 730., 239.);
            let recipes: Vec<_> = self
                .game
                .recipes
                .iter()
                .enumerate()
                .filter(|(_, r)| r.machine == b.kind)
                .map(|(i, r)| (i, r.clone()))
                .collect();
            for (row, (index, recipe)) in recipes.into_iter().enumerate() {
                let y = 258. + row as f32 * 72.;
                if button(
                    &self.font,
                    &recipe.name,
                    Rect::new(730., y, 430., 33.),
                    b.recipe == index,
                ) {
                    self.cmd(Command::Recipe {
                        world: w,
                        pos: p,
                        recipe: index,
                    });
                }
                let input = recipe
                    .inputs
                    .iter()
                    .map(|(r, n)| format!("{n} {}", r.symbol()))
                    .collect::<Vec<_>>()
                    .join(" + ");
                label(
                    &self.font,
                    &format!(
                        "{} / {} ticks / {} power{}",
                        input,
                        recipe.ticks,
                        recipe.power,
                        recipe
                            .world
                            .map_or(String::new(), |kind| format!(" / {}", loc::tr(kind.name())))
                    ),
                    730.,
                    y + 53.,
                );
            }
        }
        text(
            &self.font,
            &format!("WORK {} / BLOCKED {} TICKS", b.worked, b.idle),
            250.,
            638.,
            12,
            muted(),
        );
        if b.kind == Kind::Battery {
            text(
                &self.font,
                &format!("STORED ENERGY {} / 1000", b.energy),
                730.,
                274.,
                18,
                accent(),
            );
            if button(
                &self.font,
                if b.routing == 1 {
                    "CHARGE: SOLAR + FUEL"
                } else {
                    "CHARGE: SURPLUS SOLAR"
                },
                Rect::new(730., 315., 430., 38.),
                false,
            ) {
                settings.routing = if b.routing == 1 { 0 } else { 1 };
                changed = true;
            }
            wrapped(
                &self.font,
                "Charge and discharge are each limited to 10 energy per active tick. A Battery cannot charge during the same tick it discharges. Stored energy is never copied into a Blueprint.",
                730.,
                395.,
                430.,
                13,
                muted(),
            );
        }
        if b.kind == Kind::Splitter {
            label(&self.font, "SPLITTER OUTPUT POLICY", 730., 325.);
            for (i, name) in ["Balanced", "Forward first", "Side first"]
                .into_iter()
                .enumerate()
            {
                if button(
                    &self.font,
                    name,
                    Rect::new(730., 345. + i as f32 * 48., 430., 36.),
                    b.routing == i as u8,
                ) {
                    settings.routing = i as u8;
                    changed = true;
                }
            }
            wrapped(
                &self.font,
                "With a filter, matching items use the preferred route and can overflow to the side in a priority mode. Other materials only use the side output. Balanced filter mode preserves strict separation.",
                730.,
                521.,
                430.,
                13,
                muted(),
            );
        }
        if changed {
            self.cmd(Command::Configure {
                world: w,
                pos: p,
                settings,
            });
        }
    }
    pub(super) fn construction_overlay(&self, origin: Vec2) {
        if self.design.layer == 2
            && let Some(w) = self.game.observed
        {
            for &(a, b) in &self.game.worlds[w].power.edges {
                let a = origin + vec2((a % SIZE) as f32 + 0.5, (a / SIZE) as f32 + 0.5) * self.zoom;
                let b = origin + vec2((b % SIZE) as f32 + 0.5, (b / SIZE) as f32 + 0.5) * self.zoom;
                if MAP.contains(a) && MAP.contains(b) {
                    draw_line(a.x, a.y, b.x, b.y, 2., accent());
                }
            }
            for (&p, b) in &self.game.worlds[w].buildings {
                if !matches!(b.kind, Kind::PowerPole | Kind::PowerSwitch) {
                    continue;
                }
                let c = origin + vec2((p % SIZE) as f32 + 0.5, (p / SIZE) as f32 + 0.5) * self.zoom;
                let radius = 3. * self.zoom;
                if MAP.contains(c - Vec2::splat(radius)) && MAP.contains(c + Vec2::splat(radius)) {
                    draw_poly_lines(
                        c.x,
                        c.y,
                        4,
                        radius,
                        0.,
                        1.,
                        if b.enabled { accent() } else { amber() },
                    );
                }
            }
        }

        if self.design.layer == 1
            && let Some(w) = self.game.observed
        {
            for (&p, b) in &self.game.worlds[w].buildings {
                let pos = origin + vec2((p % SIZE) as f32, (p / SIZE) as f32) * self.zoom;
                if !MAP.contains(pos) || !MAP.contains(pos + Vec2::splat(self.zoom)) {
                    continue;
                }
                let center = pos + Vec2::splat(self.zoom / 2.);
                let color = if matches!(
                    b.status,
                    Status::OutputFull | Status::NoPower | Status::MissingInput | Status::Waiting
                ) {
                    amber()
                } else {
                    accent()
                };
                for q in absence::logistics::destinations(
                    &self.game.worlds[w],
                    p,
                    b,
                    b.output.first().unwrap_or(Resource::Ferrite),
                )
                .into_iter()
                .flatten()
                {
                    let target =
                        origin + vec2((q % SIZE) as f32 + 0.5, (q / SIZE) as f32 + 0.5) * self.zoom;
                    if MAP.contains(target) {
                        draw_line(center.x, center.y, target.x, target.y, 1.5, color);
                    }
                }
                draw_rectangle(
                    pos.x + 2.,
                    pos.y + self.zoom - 3.,
                    (self.zoom - 4.)
                        * ((b.input.total() + b.output.total()) as f32 / b.kind.capacity() as f32)
                            .min(1.),
                    2.,
                    color,
                );
            }
        }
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
                    accent(),
                );
            }
        }
        if let Some(b) = &self.design.preview {
            let affordable = self.game.lab
                || RESOURCES
                    .into_iter()
                    .all(|r| self.game.cargo.get(r) >= b.cost().get(r));
            draw_rectangle(MAP.x + 8., MAP.bottom() - 61., MAP.w - 16., 53., bg());
            text(
                &self.font,
                &format!(
                    "{} / {} structures / {}",
                    b.name,
                    b.entries.len(),
                    if affordable {
                        "CARGO READY"
                    } else {
                        "INSUFFICIENT CARGO"
                    }
                ),
                MAP.x + 20.,
                MAP.bottom() - 40.,
                12,
                if affordable { accent() } else { amber() },
            );
            text(
                &self.font,
                &format!(
                    "{} | R rotate / H,V reflect / Escape cancel",
                    stock_text(&b.cost())
                ),
                MAP.x + 20.,
                MAP.bottom() - 19.,
                11,
                muted(),
            );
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
                let blocked = (self.game.worlds[w].profile.kind
                    == absence::worldgen::WorldType::Fracture
                    && self.game.worlds[w].terrain[q] == 3)
                    || self.game.worlds[w].buildings.contains_key(&q)
                    || (e.kind == Kind::Extractor && self.game.worlds[w].deposits[q].is_none());
                let color = if blocked { amber() } else { accent() };
                box_border(Rect::new(pos.x, pos.y, self.zoom, self.zoom), color);
                configured_icon(
                    e.kind,
                    pos + Vec2::splat(self.zoom / 2.),
                    self.zoom * 0.8,
                    color,
                    e.dir,
                    e.settings.mirrored,
                );
            }
        }
    }
}
