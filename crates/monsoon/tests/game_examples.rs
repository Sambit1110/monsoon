//! The game examples in `examples/games/`, run headless with `Game`.
//! Random is always 0, so `random 1 to 20` gives 1.

use monsoon::{assets::{AssetNames, BUILTIN_SOUNDS, SoundId}, ast::Key, compile::compile, engine::*, game::*};
use std::path::{Path, PathBuf};

fn games_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/games")
}

fn example_names() -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(games_dir())
        .unwrap()
        .filter_map(|e| {
            let name = e.unwrap().file_name().into_string().unwrap();
            name.strip_suffix(".mon").map(str::to_string)
        })
        .collect();
    names.sort();
    names
}

fn source(name: &str) -> String {
    std::fs::read_to_string(games_dir().join(format!("{name}.mon"))).unwrap()
}

fn load(name: &str) -> monsoon::bytecode::Program {
    compile(&source(name)).unwrap_or_else(|e| panic!("{name}: {}", e.message))
}

fn new_game(program: &monsoon::bytecode::Program) -> Game<'_> {
    Game::with_names(program, AssetNames::builtin(), Box::new(|| 0.0))
}

fn tick(game: &mut Game, dt: f64, keys: &[Key]) -> FrameOutput {
    game.frame(&FrameInput { dt, keys_down: keys.to_vec(), clicks: vec![] })
}

fn not_failed(out: &FrameOutput, name: &str) {
    assert!(!matches!(out.state, GameState::Failed(_)), "{name}: {:?}", out.state);
}

#[test]
fn every_game_example_compiles_as_a_game() {
    let names = example_names();
    assert!(names.len() >= 7, "{names:?}");
    for name in names {
        let program = load(&name);
        assert!(program.is_game, "{name}");
    }
}

#[test]
fn every_game_example_runs_ten_seconds_without_failing() {
    for name in example_names() {
        let program = load(&name);
        let mut game = new_game(&program);
        for _ in 0..600 {
            not_failed(&tick(&mut game, 1.0 / 60.0, &[]), &name);
        }
    }
}

#[test]
fn catch_the_star_scores_when_the_star_lands_on_the_player() {
    let program = load("catch-the-star");
    let mut game = new_game(&program);
    let mut frames = vec![tick(&mut game, 0.0, &[])]; // the top-level lines run
    // Press Left and hold it for 17 frames of 1/16 s: the press and 8 repeats, so the
    // player moves 9 tiles, from column 10.5 to 1.5. The star is in column 1.
    for _ in 0..17 {
        frames.push(tick(&mut game, 0.0625, &[Key::Left]));
    }
    let player_x = frames.last().unwrap().draw.iter().find_map(|d| match d {
        DrawItem::Square { x, .. } => Some(*x),
        _ => None,
    });
    assert_eq!(player_x, Some((1.5 - 0.5) * 32.0));
    for _ in 0..200 {
        frames.push(tick(&mut game, 1.0 / 60.0, &[]));
    }
    for out in &frames {
        not_failed(out, "catch-the-star");
    }
    let scored = frames.iter().any(|out| {
        out.draw
            .iter()
            .any(|d| matches!(d, DrawItem::Text { text, .. } if text == "Score: 1"))
    });
    assert!(scored, "no frame showed \"Score: 1\"");
}

#[test]
fn catch_the_star_ends_when_a_star_is_missed() {
    let program = load("catch-the-star");
    let mut game = new_game(&program);
    let mut last = tick(&mut game, 0.1, &[]);
    for _ in 0..300 {
        last = tick(&mut game, 0.1, &[]);
        if last.state == GameState::Stopped {
            break;
        }
    }
    assert_eq!(last.state, GameState::Stopped);
}

#[test]
fn move_a_ball_moves_one_tile_per_press() {
    let program = load("move-a-ball");
    let mut game = new_game(&program);
    let circle_x = |out: &FrameOutput| {
        out.draw.iter().find_map(|d| match d {
            DrawItem::Circle { x, .. } => Some(*x),
            _ => None,
        })
    };
    let start = circle_x(&tick(&mut game, 1.0 / 60.0, &[])).unwrap();
    tick(&mut game, 1.0 / 60.0, &[Key::Right]);
    let end = circle_x(&tick(&mut game, 1.0 / 60.0, &[])).unwrap();
    assert_eq!(end, start + 32.0);
}

#[test]
fn bouncing_ball_stays_on_the_screen_and_turns_around() {
    let program = load("bouncing-ball");
    let mut game = new_game(&program);
    let (mut min_x, mut max_x, mut min_y, mut max_y) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    for _ in 0..1200 {
        let out = tick(&mut game, 1.0 / 60.0, &[]);
        for d in &out.draw {
            if let DrawItem::Circle { x, y, .. } = d {
                (min_x, max_x) = (min_x.min(*x), max_x.max(*x));
                (min_y, max_y) = (min_y.min(*y), max_y.max(*y));
            }
        }
    }
    // The ball stops against each edge of the world (1 tile in, as it is 1 tile across) and turns around there.
    assert!(min_x >= 12.0 && max_x <= 628.0 && min_y >= 12.0 && max_y <= 468.0);
    assert!(min_x < 40.0 && max_x > 600.0, "{min_x} {max_x}");
    assert!(min_y < 40.0 && max_y > 440.0, "{min_y} {max_y}");
}

#[test]
fn catch_the_star_player_cannot_leave_the_screen() {
    let program = load("catch-the-star");
    let mut game = new_game(&program);
    let player_x = |out: &FrameOutput| {
        out.draw.iter().find_map(|d| match d {
            DrawItem::Square { x, .. } => Some(*x),
            _ => None,
        })
    };
    tick(&mut game, 0.0, &[]);
    let (mut min_x, mut max_x) = (f64::MAX, f64::MIN);
    for (key, frames) in [(Key::Left, 60), (Key::Right, 120)] {
        for _ in 0..frames {
            // The game may stop if a star is missed; the player still stays put.
            let out = tick(&mut game, 0.1, &[key]);
            if let Some(x) = player_x(&out) {
                (min_x, max_x) = (min_x.min(x), max_x.max(x));
            }
        }
    }
    assert_eq!(min_x, 48.0 - 16.0); // centre at column 1.5
    assert_eq!(max_x, (19.5 - 0.5) * 32.0);
}

#[test]
fn coin_collector_scores_and_plays_a_sound() {
    let program = load("coin-collector");
    let mut game = new_game(&program);
    let coin = SoundId(BUILTIN_SOUNDS.iter().position(|n| *n == "coin").unwrap() as u16);
    tick(&mut game, 0.0, &[]); // the top-level lines run; the coin is at 2, 2
    let mut scored_at = None;
    // The coin is at 2, 2 (pixels 48, 48). Hold Up until the knight is level with it, then
    // hold Left, so the knight walks straight into the coin.
    let mut hero_y = f64::MAX;
    for i in 0..400 {
        let key = if hero_y > 52.0 { Key::Up } else { Key::Left };
        let out = tick(&mut game, 0.0625, &[key]);
        not_failed(&out, "coin-collector");
        if let Some(DrawItem::Picture { y, .. }) = out.draw.iter().find(|d| matches!(d, DrawItem::Picture { .. })) {
            hero_y = *y;
        }
        let label = out.draw.iter().any(|d| matches!(d, DrawItem::Text { text, .. } if text == "Coins: 1"));
        if label {
            assert!(out.sounds.contains(&SoundCmd::Play(coin)), "frame {i}: {:?}", out.sounds);
            scored_at = Some(i);
            break;
        }
    }
    assert!(scored_at.is_some(), "the label never showed \"Coins: 1\"");
}

#[test]
fn coin_collector_hero_stops_at_the_left_edge() {
    let program = load("coin-collector");
    let mut game = new_game(&program);
    tick(&mut game, 0.0, &[]);
    let mut hero_x = f64::MAX;
    for _ in 0..100 {
        let out = tick(&mut game, 0.1, &[Key::Left]);
        not_failed(&out, "coin-collector");
        if let Some(DrawItem::Picture { x, .. }) = out.draw.iter().find(|d| matches!(d, DrawItem::Picture { .. })) {
            hero_x = *x;
        }
    }
    // The knight's centre stops at column 1.0, which is 16 pixels in.
    assert_eq!(hero_x, 16.0);
}

fn printed_until_stopped(game: &mut Game, name: &str, keys: &[Key], max_frames: usize, lines: &mut Vec<String>) -> FrameOutput {
    let mut last = tick(game, 1.0 / 60.0, &[]);
    for _ in 0..max_frames {
        last = tick(game, 1.0 / 60.0, keys);
        not_failed(&last, name);
        lines.extend(last.printed.clone());
        if last.state == GameState::Stopped {
            break;
        }
    }
    last
}

#[test]
fn walk_around_walks_and_stops_at_the_edges_of_the_screen() {
    let program = load("walk-around");
    let mut game = new_game(&program);
    let knight = |out: &FrameOutput| {
        out.draw.iter().find_map(|d| match d {
            DrawItem::Picture { x, y, .. } => Some((*x, *y)),
            _ => None,
        })
    };
    let mut at = None;
    for _ in 0..30 {
        let out = tick(&mut game, 1.0 / 60.0, &[Key::Right]);
        not_failed(&out, "walk-around");
        at = knight(&out).or(at);
    }
    let start = knight(&tick(&mut game, 1.0 / 60.0, &[])).unwrap();
    assert!(start.0 > 32.0 * 1.0, "{start:?}");
    // Hold Left and Up for a long time: the screen's edges stop the knight with its centre 16 pixels
    // (half a tile) in from each side.
    let mut out = tick(&mut game, 1.0 / 60.0, &[]);
    for _ in 0..600 {
        out = tick(&mut game, 1.0 / 60.0, &[Key::Left, Key::Up]);
    }
    assert_eq!(knight(&out), Some((16.0, 16.0)));
    for _ in 0..1200 {
        out = tick(&mut game, 1.0 / 60.0, &[Key::Right, Key::Down]);
    }
    assert_eq!(knight(&out), Some((640.0 - 16.0, 480.0 - 16.0)));
    assert!(at.is_some());
}

#[test]
fn maze_has_one_path_to_the_treasure() {
    let program = load("maze");
    let mut game = new_game(&program);
    tick(&mut game, 0.0, &[]);
    let (right, left, down) = ([Key::Right], [Key::Left], [Key::Down]);
    // Seventeen tiles along each corridor, two tiles down each gap. A few extra frames are
    // safe, because a wall stops the knight.
    let path: Vec<(&[Key], usize)> = vec![
        (&right, 17), (&down, 2), (&left, 17), (&down, 2), (&right, 17), (&down, 2),
        (&left, 17), (&down, 2), (&right, 17), (&down, 2), (&left, 17), (&down, 2), (&right, 17),
    ];
    let mut lines = Vec::new();
    let mut last = tick(&mut game, 1.0 / 60.0, &[]);
    for (i, (keys, tiles)) in path.iter().enumerate() {
        assert_ne!(last.state, GameState::Stopped, "stopped early at leg {i}");
        for _ in 0..(tiles * 20 + 3) {
            last = tick(&mut game, 1.0 / 60.0, keys);
            not_failed(&last, "maze");
            lines.extend(last.printed.clone());
            if last.state == GameState::Stopped {
                break;
            }
        }
    }
    assert_eq!(lines, vec!["You found the treasure!".to_string()]);
    assert_eq!(last.state, GameState::Stopped);
}

#[test]
fn maze_walls_stop_the_knight() {
    let program = load("maze");
    let mut game = new_game(&program);
    tick(&mut game, 0.0, &[]);
    // Going straight down from the start runs into the wall below the first corridor.
    let mut lines = Vec::new();
    let last = printed_until_stopped(&mut game, "maze", &[Key::Down], 600, &mut lines);
    assert_eq!(last.state, GameState::Running);
    assert!(lines.is_empty());
}

#[test]
fn slime_forest_collects_a_coin_and_then_a_slime_catches_the_hero() {
    let program = load("slime-forest");
    let mut game = new_game(&program);
    tick(&mut game, 0.0, &[]);
    let mut lines = Vec::new();
    let mut labels = Vec::new();
    let mut last = tick(&mut game, 1.0 / 60.0, &[]);
    // The hero starts at 3, 3 and the nearest coin is at 6, 2: go up one tile, then right.
    for i in 0..3000 {
        let keys: Vec<Key> = if i < 21 {
            vec![Key::Up]
        } else if i < 21 + 70 {
            vec![Key::Right]
        } else {
            vec![]
        };
        last = tick(&mut game, 1.0 / 60.0, &keys);
        not_failed(&last, "slime-forest");
        lines.extend(last.printed.clone());
        for d in &last.draw {
            if let DrawItem::Text { text, .. } = d {
                labels.push(text.clone());
            }
        }
        if last.state == GameState::Stopped {
            break;
        }
    }
    assert!(labels.iter().any(|l| l == "Coins: 1"), "the label never showed Coins: 1");
    assert_eq!(lines, vec!["The slime got you! You collected 1 coins".to_string()]);
    assert_eq!(last.state, GameState::Stopped);
}

// ---- tiny-rpg ----

/// A scripted play-through of the tiny RPG. `log` gets each new speech or choice box, each sound,
/// each printed line, each change of the label and each change of area, in frame order.
struct Rpg<'a> {
    game: Game<'a>,
    log: Vec<String>,
    last_box: Option<String>,
    last_label: Option<String>,
    last_area: AreaId,
    state: GameState,
}

impl<'a> Rpg<'a> {
    fn new(program: &'a monsoon::bytecode::Program) -> Rpg<'a> {
        let mut game = new_game(program);
        tick(&mut game, 0.0, &[]);
        let last_area = game.engine().area();
        Rpg { game, log: Vec::new(), last_box: None, last_label: None, last_area, state: GameState::Running }
    }

    fn step(&mut self, keys: &[Key]) {
        let out = tick(&mut self.game, 1.0 / 60.0, keys);
        not_failed(&out, "tiny-rpg");
        for s in &out.sounds {
            let SoundCmd::Play(id) = s else { continue };
            self.log.push(format!("sound {}", BUILTIN_SOUNDS[id.0 as usize]));
        }
        for line in &out.printed {
            self.log.push(format!("print {line}"));
        }
        let mut shown = None;
        let mut label = None;
        for d in &out.draw {
            match d {
                DrawItem::Speech { name, text } => shown = Some(format!("say [{}] {text}", name.as_deref().unwrap_or(""))),
                DrawItem::Choices { name, text, options, .. } => {
                    shown = Some(format!("choose [{}] {} {:?}", name.as_deref().unwrap_or(""), text.as_deref().unwrap_or(""), options))
                }
                DrawItem::Text { text, .. } if text.starts_with("Coins: ") => label = Some(text.clone()),
                _ => {}
            }
        }
        if shown != self.last_box {
            if let Some(b) = &shown {
                self.log.push(b.clone());
            }
            self.last_box = shown;
        }
        if label.is_some() && label != self.last_label {
            self.log.push(format!("label {}", label.as_ref().unwrap()));
            self.last_label = label;
        }
        let area = self.game.engine().area();
        if area != self.last_area {
            self.log.push(format!("area {}", self.game.engine().area_name(area)));
            self.last_area = area;
        }
        self.state = out.state;
    }

    fn hero(&self) -> (f64, f64) {
        let t = self.game.engine().thing(self.game.engine().hero().expect("a hero"));
        (t.x, t.y)
    }

    /// Hold `key` until `done` says the hero has arrived, in at most `max` frames.
    fn walk(&mut self, key: Key, max: usize, done: impl Fn(&Rpg) -> bool) {
        for _ in 0..max {
            if done(self) {
                return;
            }
            self.step(&[key]);
        }
        panic!("the hero never arrived: at {:?} in {:?}", self.hero(), self.log);
    }

    fn wait(&mut self, frames: usize) {
        for _ in 0..frames {
            self.step(&[]);
        }
    }

    /// A fresh press of `key`: let go, press, let go.
    fn press(&mut self, key: Key) {
        self.step(&[]);
        self.step(&[key]);
        self.step(&[]);
    }

    /// Collect the village coin at 6, 2 and walk to the old man, facing him.
    fn to_the_old_man(&mut self) {
        self.walk(Key::Up, 100, |r| r.hero().1 <= 2.0);
        self.walk(Key::Right, 200, |r| r.hero().0 >= 7.0);
        self.walk(Key::Down, 100, |r| r.hero().1 >= 3.0);
        self.walk(Key::Right, 200, |r| r.hero().0 >= 8.5);
        self.wait(2);
    }

    /// Hold `key` until the hero has gone through a door into the other area.
    fn through(&mut self, key: Key) {
        let from = self.last_area;
        self.walk(key, 600, |r| r.last_area != from);
        self.wait(2);
    }

    /// Walk from the old man to the village door, keeping off the coin at 11, 4.
    fn to_the_village_door(&mut self) {
        self.walk(Key::Up, 100, |r| r.hero().1 <= 2.2);
        self.walk(Key::Right, 400, |r| r.hero().0 >= 18.0);
        self.walk(Key::Down, 100, |r| r.hero().1 >= 3.0);
        self.through(Key::Right);
    }
}

fn strings(lines: &[&str]) -> Vec<String> {
    lines.iter().map(|s| s.to_string()).collect()
}

#[test]
fn tiny_rpg_plays_through() {
    let program = load("tiny-rpg");
    let mut rpg = Rpg::new(&program);
    rpg.to_the_old_man();
    rpg.press(Key::Space); // opens the first box
    rpg.press(Key::Space); // closes it, and the choice shows
    rpg.press(Key::Space); // the first button, "Give me a sword"
    rpg.press(Key::Space); // closes "Take it. Be careful!"
    assert_eq!(rpg.state, GameState::Running);
    rpg.to_the_village_door();
    // Both slimes come to the hero; each one is removed.
    rpg.wait(600);
    rpg.walk(Key::Down, 100, |r| r.hero().1 >= 3.0);
    rpg.walk(Key::Right, 400, |r| r.hero().0 >= 6.0);
    rpg.wait(2);
    rpg.walk(Key::Up, 100, |r| r.hero().1 <= 2.0);
    rpg.through(Key::Left);
    assert_eq!(
        rpg.log,
        strings(&[
            "label Coins: 0",
            "sound coin",
            "label Coins: 1",
            "say [old man] The cave to the east is full of slimes.",
            "choose [old man] The cave to the east is full of slimes. [\"Give me a sword\", \"Bye\"]",
            "say [old man] Take it. Be careful!",
            "sound door",
            "area cave",
            "sound hit",
            "sound hit",
            "sound coin",
            "label Coins: 2",
            "sound door",
            "area village",
        ])
    );
}

#[test]
fn tiny_rpg_without_the_sword_ends() {
    let program = load("tiny-rpg");
    let mut rpg = Rpg::new(&program);
    rpg.to_the_old_man();
    rpg.press(Key::Space); // opens the first box
    rpg.press(Key::Space); // closes it, and the choice shows
    rpg.step(&[Key::Down]);
    rpg.press(Key::Space); // the second button, "Bye"
    rpg.to_the_village_door();
    rpg.wait(600); // a slime reaches the hero and the box stays up
    assert_eq!(rpg.state, GameState::Running);
    rpg.press(Key::Space);
    assert_eq!(rpg.state, GameState::Stopped);
    assert_eq!(
        rpg.log,
        strings(&[
            "label Coins: 0",
            "sound coin",
            "label Coins: 1",
            "say [old man] The cave to the east is full of slimes.",
            "choose [old man] The cave to the east is full of slimes. [\"Give me a sword\", \"Bye\"]",
            "sound door",
            "area cave",
            "say [] Ouch! The slime got you.",
            "print You collected 1 coins",
        ])
    );
}

#[test]
fn knight_and_slime_runs_and_the_slime_chases() {
    let program = load("knight-and-slime");
    let mut game = new_game(&program);
    let pictures = |out: &FrameOutput| -> Vec<(f64, f64)> {
        out.draw
            .iter()
            .filter_map(|d| match d {
                DrawItem::Picture { x, y, .. } => Some((*x, *y)),
                _ => None,
            })
            .collect()
    };
    let start = pictures(&tick(&mut game, 1.0 / 60.0, &[]));
    let mut last = tick(&mut game, 1.0 / 60.0, &[]);
    for _ in 0..120 {
        last = tick(&mut game, 1.0 / 60.0, &[]);
        not_failed(&last, "knight-and-slime");
    }
    assert_eq!(last.state, GameState::Running);
    assert_ne!(pictures(&last), start, "with no keys held, the slime still moves");
}
