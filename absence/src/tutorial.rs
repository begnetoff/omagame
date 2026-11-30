//! Guided practice uses the ordinary campaign rules and validated commands.
use crate::sim::*;
pub const START: usize = 29 * SIZE + 26;
pub const GENERATOR: usize = START + SIZE;
pub const STORAGE: usize = START + 3;
pub const STEPS: usize = 8;

pub struct Tutorial {
    pub held: Game,
    pub from_title: bool,
    pub was_ephemeral: bool,
    pub step: usize,
    collected: bool,
}
impl Tutorial {
    pub fn begin(game: &mut Game, from_title: bool, was_ephemeral: bool) -> Self {
        let held = std::mem::replace(game, Game::new(7421));
        Self {
            held,
            from_title,
            was_ephemeral,
            step: 0,
            collected: false,
        }
    }
    pub fn restart(&mut self, game: &mut Game) {
        *game = Game::new(7421);
        self.step = 0;
        self.collected = false;
    }
    pub fn record(&mut self, command: &Command, succeeded: bool) {
        if succeeded
            && self.step == 5
            && matches!(command, Command::Collect { world: 0, pos } if *pos == STORAGE)
        {
            self.collected = true;
        }
    }
    pub fn ready(&self, game: &Game) -> bool {
        let world = &game.worlds[0];
        let built = |pos, kind| {
            world
                .buildings
                .get(&pos)
                .is_some_and(|b| b.kind == kind && b.dir == 0)
        };
        match self.step {
            0 => true,
            1 => built(START, Kind::Extractor),
            2 => {
                built(START + 1, Kind::Conveyor)
                    && built(START + 2, Kind::Furnace)
                    && built(STORAGE, Kind::Storage)
            }
            3 => {
                built(GENERATOR, Kind::Generator)
                    && world.buildings[&GENERATOR].input.get(Resource::Carbon) > 0
            }
            4 => game.observed != Some(0) && world.produced.get(Resource::Alloy) >= 5,
            5 => game.observed == Some(0) && self.collected && game.cargo.get(Resource::Alloy) >= 2,
            6 => game.electronics,
            _ => false,
        }
    }
    pub fn advance(&mut self, game: &Game) -> bool {
        if !self.ready(game) {
            return false;
        }
        self.step = (self.step + 1).min(STEPS - 1);
        true
    }
    pub fn target(&self) -> Option<usize> {
        match self.step {
            1 => Some(START),
            2 => Some(START + 1),
            3 => Some(GENERATOR),
            5 => Some(STORAGE),
            _ => None,
        }
    }
    pub fn title(&self) -> &'static str {
        [
            "Attention is your first tool",
            "Find the ore",
            "Give materials a path",
            "Give the factory power",
            "Let go of this world",
            "Return and collect",
            "Turn production into knowledge",
            "You made a first signal",
        ][self.step]
    }
    pub fn instruction(&self) -> &'static str {
        [
            "This is a separate practice universe. Your campaign is held safely. The world you observe is frozen; the others can work. Complete each task, then choose Next. WASD moves the camera; the wheel zooms.",
            "Choose Extractor [1], then click the marked Ferrite tile (26, 29). Its output must face right; R rotates. The machine is frozen while you look at this world. Escape puts the tool away.",
            "Build right-facing Conveyor [2] at (27, 29), Furnace [3] at (28, 29), and Storage [5] at (29, 29). Follow the three marked tiles. Ferrite will travel right, become Alloy, then wait in Storage.",
            "Build Generator [4] on the marked tile (26, 30). Escape puts the tool away. Select the Generator and click LOAD CARBON in its inspector. Fuel in cargo alone does not power machines.",
            "Click Foundry in the left world list, or press Tab. Leave Origin unobserved until its furnace has produced 5 Alloy. This takes about 12 seconds. You can watch the count here; switching worlds adds no free ticks.",
            "Click Origin, or press Ctrl+1. Time there stops immediately. Escape puts any tool away. Select Storage on the marked tile (29, 29), then click COLLECT UP TO 10 in the inspector. Your Alloy moves into cargo.",
            "Press T to open Research. Discover Electronics, using 2 Alloy and 4 Conductors from cargo. Your furnace has already met the 5-Alloy production requirement. Close the panel with Escape to continue.",
            "You can now extract, transport, smelt, power a factory and use observation deliberately. In a campaign, make Circuits, research Interconnection and link two Portals. F1 explains the next systems. Replay practice whenever you want.",
        ][self.step]
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn command(g: &mut Game, t: &mut Tutorial, c: Command) {
        let result = g.command(c.clone());
        t.record(&c, result.is_ok());
        result.unwrap();
    }
    #[test]
    fn normal_commands_complete_practice_without_mutating_the_held_campaign() {
        let mut game = Game::new(150);
        game.advance(123);
        let before = serde_json::to_string(&game).unwrap();
        let mut t = Tutorial::begin(&mut game, false, false);
        assert!(t.advance(&game));
        assert!(!t.advance(&game));
        for (p, k) in [
            (START, Kind::Extractor),
            (START + 1, Kind::Conveyor),
            (START + 2, Kind::Furnace),
            (STORAGE, Kind::Storage),
            (GENERATOR, Kind::Generator),
        ] {
            command(
                &mut game,
                &mut t,
                Command::Build {
                    world: 0,
                    pos: p,
                    kind: k,
                    dir: 0,
                },
            );
        }
        assert!(t.advance(&game));
        assert!(t.advance(&game));
        assert!(!t.advance(&game));
        command(
            &mut game,
            &mut t,
            Command::Load {
                world: 0,
                pos: GENERATOR,
                resource: Resource::Carbon,
            },
        );
        assert!(t.advance(&game));
        game.advance(200);
        assert_eq!(game.worlds[0].ticks, 0);
        assert!(!t.advance(&game));
        command(&mut game, &mut t, Command::Observe(Some(1)));
        game.advance(130);
        assert!(t.advance(&game));
        assert!(!t.advance(&game));
        command(&mut game, &mut t, Command::Observe(Some(0)));
        assert!(!t.advance(&game));
        command(
            &mut game,
            &mut t,
            Command::Collect {
                world: 0,
                pos: STORAGE,
            },
        );
        assert!(t.advance(&game));
        assert!(!t.advance(&game));
        command(&mut game, &mut t, Command::Research);
        assert!(t.advance(&game));
        assert_eq!(t.step, STEPS - 1);
        assert_eq!(serde_json::to_string(&t.held).unwrap(), before);
        game = t.held;
        assert_eq!(serde_json::to_string(&game).unwrap(), before);
    }
}
