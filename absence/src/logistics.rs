use crate::sim::*;
pub const UNDERGROUND_RANGE: usize = 6;
pub fn tunnel_exit(world: &World, pos: usize, dir: u8) -> Option<usize> {
    let mut current = pos;
    for _ in 0..UNDERGROUND_RANGE {
        current = neighbor(current, dir)?;
        if world
            .buildings
            .get(&current)
            .is_some_and(|b| b.kind == Kind::UndergroundOut && b.dir == dir && b.enabled)
        {
            return Some(current);
        }
    }
    None
}
pub fn destinations(world: &World, pos: usize, b: &Building, r: Resource) -> [Option<usize>; 2] {
    if b.kind == Kind::UndergroundIn {
        return [tunnel_exit(world, pos, b.dir), None];
    }
    if b.kind != Kind::Splitter {
        return [neighbor(pos, b.dir), None];
    }
    let side = (b.dir + if b.mirrored { 3 } else { 1 }) % 4;
    let forward = neighbor(pos, b.dir);
    let right = neighbor(pos, side);
    if let Some(filter) = b.filter {
        if r != filter {
            return [right, None];
        }
        return match b.routing {
            1 => [forward, right],
            2 => [right, forward],
            _ => [forward, None],
        };
    }
    match b.routing {
        1 => [forward, right],
        2 => [right, forward],
        _ => {
            if b.route == 0 {
                [forward, right]
            } else {
                [right, forward]
            }
        }
    }
}
