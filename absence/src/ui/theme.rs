//! Code-native art: every sprite cell is rasterized into the physical framebuffer.
use super::*;
use serde::{Deserialize, Serialize};
use std::cell::Cell;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    #[default]
    Foundry,
    Blueprint,
    Classic,
}
impl Theme {
    pub const ALL: [Self; 3] = [Self::Foundry, Self::Blueprint, Self::Classic];
    pub fn name(self) -> &'static str {
        match self {
            Self::Foundry => "SIGNAL FOUNDRY",
            Self::Blueprint => "PAPER UNIVERSE",
            Self::Classic => "CLASSIC SIGNAL",
        }
    }
    pub fn description(self) -> &'static str {
        match self {
            Self::Foundry => {
                "Pixel machinery, mineral mosaics and warm copper. Each world has its own geology."
            }
            Self::Blueprint => {
                "An ivory engineering notebook: ink contours, survey hatching and precise diagrams."
            }
            Self::Classic => {
                "The original quiet observatory. Fine vectors, dark glass and a mint signal."
            }
        }
    }
}
thread_local! { static ACTIVE: Cell<Theme> = const { Cell::new(Theme::Foundry) }; }
pub fn set(theme: Theme) {
    ACTIVE.set(theme);
}
pub fn current() -> Theme {
    ACTIVE.get()
}
fn rgb(hex: u32) -> Color {
    Color::from_rgba((hex >> 16) as u8, (hex >> 8) as u8, hex as u8, 255)
}
fn palette(i: usize) -> Color {
    let colors = match current() {
        Theme::Foundry => [
            0x131523, 0x1d2433, 0x394456, 0xeee5cd, 0x9ca8b5, 0x76dbbb, 0xffb66c,
        ],
        Theme::Blueprint => [
            0xece7d5, 0xf8f2df, 0xaaa68e, 0x263c50, 0x60717a, 0x147b78, 0xb25d31,
        ],
        Theme::Classic => [
            0x060b0f, 0x0b1216, 0x1f3038, 0xd4e3e0, 0x64828a, 0x61e8bd, 0xf5b359,
        ],
    };
    rgb(colors[i])
}
pub fn bg() -> Color {
    palette(0)
}
pub fn panel() -> Color {
    palette(1)
}
pub fn edge() -> Color {
    palette(2)
}
pub fn ink() -> Color {
    palette(3)
}
pub fn muted() -> Color {
    palette(4)
}
pub fn accent() -> Color {
    palette(5)
}
pub fn amber() -> Color {
    palette(6)
}
pub fn wash(c: Color, amount: f32) -> Color {
    let b = bg();
    Color::new(
        b.r + (c.r - b.r) * amount,
        b.g + (c.g - b.g) * amount,
        b.b + (c.b - b.b) * amount,
        1.,
    )
}
pub fn terrain(world: usize, pos: usize, shade: u8, r: Rect, grid: bool) {
    let c = match world % 4 {
        0 => rgb(0x55756b),
        1 => rgb(0x99664c),
        2 => rgb(0x6c779d),
        _ => rgb(0x7f6091),
    };
    let n = (pos as u32).wrapping_mul(0x45d9f3b).rotate_left(11);
    let fill = wash(
        c,
        match current() {
            Theme::Foundry => 0.10 + shade as f32 * 0.055,
            _ => 0.04 + shade as f32 * 0.025,
        },
    );
    draw_rectangle(r.x, r.y, r.w, r.h, fill);
    if current() == Theme::Foundry && r.w >= 14. {
        let u = r.w / 12.;
        for (dx, dy) in [(2., 8.), (8., 3.)] {
            if n & (1 << (dx as u32)) != 0 {
                draw_rectangle(r.x + u * dx, r.y + u * dy, u * 2., u, wash(c, 0.30));
                draw_rectangle(r.x + u * dx, r.y + u * (dy + 1.), u, u, wash(c, 0.19));
            }
        }
    } else if current() == Theme::Blueprint && shade > 1 && r.w >= 18. && pos.is_multiple_of(3) {
        draw_line(
            r.x + 3.,
            r.y + r.h - 4.,
            r.x + r.w - 4.,
            r.y + 3.,
            0.5,
            wash(c, 0.28),
        );
    }
    if grid {
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 0.5, wash(edge(), 0.35));
    }
}
pub fn ore(r: Rect, c: Color, resource: Resource, pos: usize) -> bool {
    if current() != Theme::Foundry {
        return false;
    }
    draw_rectangle(r.x + 1., r.y + 1., r.w - 2., r.h - 2., wash(c, 0.18));
    let u = r.w / 12.;
    let seed = pos % 3;
    for (i, (x, y, w, h)) in [(2., 3., 4., 3.), (6., 6., 4., 4.), (3., 8., 2., 2.)]
        .into_iter()
        .enumerate()
    {
        let y = y + if seed == i { -1. } else { 0. };
        let stone = Rect::new(r.x + x * u, r.y + y * u, w * u, h * u);
        draw_rectangle(stone.x, stone.y, stone.w, stone.h, wash(c, 0.56));
        draw_rectangle(stone.x, stone.y, stone.w - u, u, c);
        if resource == Resource::Crystal || resource == Resource::Silicate {
            draw_rectangle(stone.x + u, stone.y - u, u, u * 2., c);
        }
    }
    true
}
// Twelve-cell sprites use shared materials, with a distinct silhouette per machine.
fn sprite(kind: Kind) -> [&'static str; 12] {
    match kind {
        Kind::Extractor => [
            "............",
            "..mmm..mmm..",
            "..mWWWWmm...",
            "...mGGm.....",
            "...mGGm.....",
            "..mmGGmm....",
            "..mWGGWm....",
            "..mWGGWm....",
            "..mmAmmm....",
            ".mmmAAmmm...",
            ".mDDDDDDm...",
            "............",
        ],
        Kind::Conveyor => [
            "............",
            "............",
            ".mmmmmmmmmm.",
            ".mDDDDDDDDm.",
            ".mAA..AA..m.",
            ".m.AA..AA.m.",
            ".m..AA..AAm.",
            ".m.AA..AA.m.",
            ".mAA..AA..m.",
            ".mmmmmmmmmm.",
            "............",
            "............",
        ],
        Kind::Furnace => [
            "......mm....",
            "......mm....",
            "..mmmmmmmm..",
            "..mWWWWWmm..",
            "..mDDDDDDm..",
            "..mDAAAADm..",
            "..mDAWWADm..",
            "..mDAAAADm..",
            "..mDDDDDDm..",
            "..mWWWWWmm..",
            "..mm....mm..",
            "............",
        ],
        Kind::Generator => [
            "............",
            ".mmm....mmm.",
            ".mWmmmmmmWm.",
            ".mmDDDDDDmm.",
            "..mGGGGGGm..",
            "..mGGWWGGm..",
            "..mGGWGGGm..",
            "..mGGGGGGm..",
            ".mmDDDDDDmm.",
            ".mWmmmmmmWm.",
            ".mmm....mmm.",
            "............",
        ],
        Kind::Storage => [
            "............",
            "..mmmmmmmm..",
            ".mWWWWWWWWm.",
            ".mmmmmmmmmm.",
            ".mDDmDDmDDm.",
            ".mDDmDDmDDm.",
            ".mDDmAAmDDm.",
            ".mDDmAAmDDm.",
            ".mDDmDDmDDm.",
            ".mmmmmmmmmm.",
            "..DDDDDDDD..",
            "............",
        ],
        Kind::Assembler => [
            "............",
            "..mmmmmmmm..",
            "..mWWWWWWm..",
            ".mmDDDDDDmm.",
            ".mDGWWWGDmm.",
            ".mDGWDWGDmm.",
            ".mDGWWWGDmm.",
            ".mmDDDDDDmm.",
            "..mAAmmAAm..",
            "..mmmmmmmm..",
            "..mm....mm..",
            "............",
        ],
        Kind::Portal => [
            "....mmmm....",
            "..mmmGGmmm..",
            "..mGGWWGGm..",
            ".mmGWDDWGmm.",
            ".mGWDDDDWGm.",
            ".mGWDDDDWGm.",
            ".mGWDDDDWGm.",
            ".mGWDDDDWGm.",
            ".mmGWDDWGmm.",
            "..mGGWWGGm..",
            "..mmmGGmmm..",
            "....mmmm....",
        ],
        Kind::Solar => [
            ".........AA.",
            ".mmmmmmm.AA.",
            ".mGGmGGm....",
            ".mGGmGGm....",
            ".mmmmmmm....",
            ".mGGmGGm....",
            ".mGGmGGm....",
            ".mmmmmmm....",
            "....mm......",
            "....mm......",
            "..mmmmmm....",
            "............",
        ],
        Kind::Splitter => [
            "............",
            "............",
            ".mmmmmmmmmm.",
            ".mDDDDDDDDm.",
            ".mAA..AAAAm.",
            ".m.AAAA...m.",
            ".m..AA....m.",
            ".m..AA....m.",
            ".m..AA....m.",
            ".mmmmAmmmmm.",
            "....AA......",
            "............",
        ],
        Kind::UndergroundIn | Kind::UndergroundOut => [
            "............",
            "..mmmmmmm...",
            ".mmWWWWWWm..",
            ".mDDDDDDDDm.",
            ".mDAA..AADm.",
            ".mD.AAAA.Dm.",
            ".mD..AA..Dm.",
            ".mD.AAAA.Dm.",
            ".mDAA..AADm.",
            ".mmmmmmmmmm.",
            "............",
            "............",
        ],
        Kind::PowerPole => [
            ".....mm.....",
            ".....WW.....",
            "..mmWmmWmm..",
            "..GGmmmmGG..",
            ".....mm.....",
            ".....mm.....",
            ".....mm.....",
            ".....mm.....",
            ".....mm.....",
            "....mmmm....",
            "...mmmmmm...",
            "............",
        ],
        Kind::Battery => [
            "....mmmm....",
            "..mmmmmmmm..",
            "..mWWWWWWm..",
            "..mDDDDDDm..",
            "..mGGGGGGm..",
            "..mGGGGGGm..",
            "..mDDDDDDm..",
            "..mGGGGGGm..",
            "..mGGGGGGm..",
            "..mDDDDDDm..",
            "..mmmmmmmm..",
            "............",
        ],
        Kind::PowerSwitch => [
            "............",
            "............",
            "..mm....mm..",
            ".mGGm..mGGm.",
            "..mm.W..mm..",
            "....W.......",
            "...W........",
            "..mm....mm..",
            ".mGGm..mGGm.",
            "..mm....mm..",
            "............",
            "............",
        ],
        Kind::LabSource | Kind::LabSink => [
            "............",
            "...mmmmmm...",
            "..mWWWWWWm..",
            ".mWGGGGGGWm.",
            ".mWGmGGmGWm.",
            ".mWGGmmGGWm.",
            ".mWGGmmGGWm.",
            ".mWGmGGmGWm.",
            ".mWGGGGGGWm.",
            "..mWWWWWWm..",
            "...mmmmmm...",
            "............",
        ],
    }
}
pub fn machine(kind: Kind, center: Vec2, size: f32, color: Color, dir: u8, mirrored: bool) -> bool {
    if current() != Theme::Foundry {
        return false;
    }
    let art = sprite(kind);
    let unit = size / 12.;
    let directional = matches!(
        kind,
        Kind::Conveyor | Kind::Splitter | Kind::UndergroundIn | Kind::UndergroundOut
    );
    for (y, row) in art.into_iter().enumerate() {
        let mut x = 0;
        while x < 12 {
            let ch = row.as_bytes()[x];
            let start = x;
            while x < 12 && row.as_bytes()[x] == ch {
                x += 1;
            }
            if ch == b'.' {
                continue;
            }
            let c = match ch {
                b'W' => ink(),
                b'G' => color,
                b'A' => amber(),
                b'D' => bg(),
                _ => muted(),
            };
            let length = (x - start) as f32;
            let dx = start as f32 - 6.;
            let dy = if mirrored {
                5. - y as f32
            } else {
                y as f32 - 6.
            };
            let (dx, dy, width, height) = if directional {
                match dir % 4 {
                    1 => (-dy - 1., dx, 1., length),
                    2 => (-dx - length, -dy - 1., length, 1.),
                    3 => (dy, -dx - length, 1., length),
                    _ => (dx, dy, length, 1.),
                }
            } else {
                (dx, dy, length, 1.)
            };
            draw_rectangle(
                center.x + dx * unit,
                center.y + dy * unit,
                width * unit,
                height * unit,
                c,
            );
        }
    }
    true
}
pub fn title_art(font: &Font) {
    if current() == Theme::Classic {
        return;
    }
    let r = Rect::new(790., 240., 500., 370.);
    draw_rectangle(r.x, r.y, r.w, r.h, bg());
    for y in 0..7 {
        for x in 0..10 {
            terrain(
                y / 2,
                y * 64 + x,
                ((x + y) % 3) as u8,
                Rect::new(r.x + x as f32 * 50., r.y + y as f32 * 50., 50., 50.),
                true,
            );
        }
    }
    for (i, k) in [
        Kind::Extractor,
        Kind::Conveyor,
        Kind::Furnace,
        Kind::Conveyor,
        Kind::Storage,
    ]
    .into_iter()
    .enumerate()
    {
        icon(
            k,
            vec2(865. + i as f32 * 75., 415.),
            52.,
            if k == Kind::Furnace {
                amber()
            } else {
                accent()
            },
            0,
        );
    }
    icon(Kind::Generator, vec2(865., 490.), 52., accent(), 0);
    for (i, k) in [Kind::Portal, Kind::Solar, Kind::Battery]
        .into_iter()
        .enumerate()
    {
        icon(k, vec2(965. + i as f32 * 75., 315.), 46., accent(), 0);
    }
    label(font, "A FACTORY BETWEEN MOMENTS", 835., 652.);
    line(835., 670., 400.);
}
