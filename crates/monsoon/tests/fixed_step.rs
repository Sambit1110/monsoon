use monsoon::{ast::Key, compile::compile, engine::*, game::*};

fn count(hz: u32, seconds: u32) -> usize {
    let mut f = FixedStep::new();
    (0..hz * seconds).map(|_| f.steps(1.0 / hz as f64)).sum()
}

#[test]
fn one_second_is_sixty_steps_at_any_refresh_rate() {
    for hz in [30, 60, 75, 120, 144, 240] {
        let n = count(hz, 1);
        if 60 % hz == 0 || hz % 60 == 0 {
            assert_eq!(n, 60, "{hz} Hz");
        } else {
            assert!((59..=60).contains(&n), "{hz} Hz gave {n}");
        }
    }
    assert_eq!(count(60, 10), 600);
    assert_eq!(count(120, 10), 600);
    assert_eq!(count(240, 10), 600);
}

#[test]
fn a_long_pause_is_capped_at_six_steps_and_the_rest_dropped() {
    let mut f = FixedStep::new();
    assert_eq!(f.steps(2.0), 6);
    assert_eq!(f.steps(0.0), 0);
    assert_eq!(f.steps(1.0 / 60.0), 1);
}

#[test]
fn bad_times_count_as_nothing() {
    let mut f = FixedStep::new();
    assert_eq!(f.steps(f64::NAN), 0);
    assert_eq!(f.steps(-1.0), 0);
    assert_eq!(f.steps(0.0), 0);
    assert_eq!(f.steps(f64::INFINITY), 6);
}

#[test]
fn a_slow_frame_runs_the_steps_it_missed() {
    let mut f = FixedStep::new();
    assert_eq!(f.steps(0.05), 3);
}

/// Drives a game like the window does, for `seconds` of real time at `hz`.
fn ball_x_after(hz: u32, seconds: u32) -> f64 {
    let p = compile("ball = circle red\nforever\n    move ball right 0.01").unwrap();
    let mut game = Game::new(&p, Box::new(|| 0.0));
    let mut f = FixedStep::new();
    let mut x = 0.0;
    for _ in 0..hz * seconds {
        for _ in 0..f.steps(1.0 / hz as f64) {
            let out = game.frame(&FrameInput { dt: 1.0 / 60.0, keys_down: Vec::<Key>::new(), clicks: vec![] });
            x = out.draw.iter().find_map(|d| match d { DrawItem::Circle { x, .. } => Some(*x), _ => None }).unwrap();
        }
    }
    x
}

#[test]
fn a_forever_block_moves_the_same_distance_at_60_and_120_hz() {
    let (a, b, c) = (ball_x_after(60, 1), ball_x_after(120, 1), ball_x_after(240, 1));
    assert_eq!(a, b);
    assert_eq!(a, c);
    // pixel (10.5 - 0.5) tiles start, 60 steps (the first frame only runs the top-level lines) of 0.01 tiles.
    assert!((a / 32.0 - (10.0 + 0.59)).abs() < 1e-6, "{a}");
}
