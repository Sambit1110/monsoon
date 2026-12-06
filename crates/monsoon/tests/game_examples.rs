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
    assert!(names.len() >= 3, "{names:?}");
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
    for _ in 0..3000 {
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
