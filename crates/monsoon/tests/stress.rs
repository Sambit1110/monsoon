//! A big world with many chasers must stay fast. Run it with:
//! `cargo test --release -p monsoon --test stress -- --ignored`

use monsoon::{ast::Key, compile::compile, game::*};
use std::time::Instant;

#[test]
#[ignore]
fn two_hundred_chasers_in_a_big_world() {
    const SIZE: usize = 200;
    let mut rows = vec![vec!['.'; SIZE]; SIZE];
    for i in 0..SIZE {
        rows[0][i] = 'W';
        rows[SIZE - 1][i] = 'W';
        rows[i][0] = 'W';
        rows[i][SIZE - 1] = 'W';
    }
    // 400 interior wall tiles spread over the world by a fixed rule.
    let mut placed = 0;
    let mut k: usize = 7;
    while placed < 400 {
        k = (k * 7919 + 13) % (SIZE * SIZE);
        let (x, y) = (k % SIZE, k / SIZE);
        if x > 2 && y > 2 && x < SIZE - 1 && y < SIZE - 1 && rows[y][x] == '.' {
            rows[y][x] = 'W';
            placed += 1;
        }
    }
    rows[SIZE / 2][5] = '@';
    // 200 slimes, 4 tiles apart, in the middle and at the right of the world.
    let mut slimes = 0;
    'outer: for y in (10..SIZE - 5).step_by(14) {
        for x in (40..SIZE - 5).step_by(11) {
            if rows[y][x] == '.' {
                rows[y][x] = 's';
                slimes += 1;
                if slimes == 200 {
                    break 'outer;
                }
            }
        }
    }
    assert_eq!(slimes, 200);
    let mut src = String::from("W is wall, solid\ns is slime\n@ is hero, picture knight\nworld\n");
    for row in &rows {
        src.push_str("    ");
        src.extend(row.iter());
        src.push('\n');
    }
    src.push_str("hero moves with arrow keys\nslime chases hero\ncamera follows hero\n");
    let program = compile(&src).unwrap_or_else(|e| panic!("line {}: {}", e.line, e.message));
    let mut game = Game::new(&program, Box::new(|| 0.0));
    let start = Instant::now();
    let mut drawn = 0;
    for _ in 0..600 {
        let out = game.frame(&FrameInput { dt: 1.0 / 60.0, keys_down: vec![Key::Right], clicks: vec![] });
        assert!(!matches!(out.state, GameState::Failed(_)), "{:?}", out.state);
        drawn += out.draw.len();
    }
    let seconds = start.elapsed().as_secs_f64();
    println!("600 frames took {seconds:.3} s, drew {drawn} items");
    assert!(seconds < 3.0, "600 frames took {seconds:.3} s");
}
