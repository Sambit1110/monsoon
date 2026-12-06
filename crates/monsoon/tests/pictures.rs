use monsoon::{assets::*, ast::Key, bytecode::{FileKind, FileUse, Program}, compile::compile, engine::*, game::*};

fn err(src: &str) -> String { compile(src).err().expect("should not compile").message }

#[test]
fn a_picture_makes_a_game() {
    assert!(compile("hero = picture knight at 3, 4").unwrap().is_game);
    assert!(compile("picture key at 3, 3").unwrap().is_game);
    assert!(compile("p = picture \"art/Hero.PNG\" size 2").unwrap().is_game);
}
#[test]
fn files_are_listed_once_in_order() {
    let p = compile("a = picture \"a.png\"\nplay sound \"b.ogg\"\nc = picture \"a.png\"\npicture of a = \"d.png\"").unwrap();
    assert_eq!(p.files, vec![
        FileUse { kind: FileKind::Picture, file: "a.png".into(), line: 1 },
        FileUse { kind: FileKind::Sound, file: "b.ogg".into(), line: 2 },
        FileUse { kind: FileKind::Picture, file: "d.png".into(), line: 4 },
    ]);
}
#[test]
fn unknown_builtins_suggest_a_name() {
    assert_eq!(err("hero = picture knigt"), "Monsoon has no built-in picture called `knigt`. Did you mean `knight`?");
    assert_eq!(err("b = circle red\nplay sound con"), "Monsoon has no built-in sound called `con`. Did you mean `coin`?");
    assert_eq!(err("hero = picture zebra"), "Monsoon has no built-in picture called `zebra`. To use your own picture, write its file name in quotes, like `picture \"zebra.png\"`.");
}
#[test]
fn wrong_file_types_are_caught_early() {
    assert_eq!(err("hero = picture \"hero.jpg\""), "Monsoon can only use PNG pictures. Save hero.jpg as a .png file and use that.");
    assert_eq!(err("b = circle red\nplay sound \"jump.mp3\""), "Monsoon can only play WAV and OGG sounds. Save jump.mp3 as a .wav or .ogg file and use that.");
}
#[test]
fn music_needs_a_file_for_now() {
    assert_eq!(err("b = circle red\nplay music forest"), "Monsoon doesn't have built-in music yet. Use your own music file, like `play music \"song.ogg\"`.");
}
#[test]
fn play_needs_a_game() {
    assert_eq!(err("print 1\nplay sound coin"), "`play` works in games. To make a game, add a picture or a shape, like `hero = picture knight`.");
    assert_eq!(err("print 1\nstop music"), "`stop music` works in games. To make a game, add a picture or a shape, like `hero = picture knight`.");
}
#[test]
fn pictures_have_no_colour_option() {
    assert_eq!(err("hero = picture knight red"), "A picture keeps its own colours, so it can't be `red`. For a coloured shape, use `circle red` or `square red`.");
}
#[test]
fn the_four_new_words_cannot_be_names() {
    for w in ["picture", "play", "sound", "music"] {
        assert!(compile(&format!("{w} = 5")).is_err(), "{w}");
    }
}

// ---- running pictures and sound ----

/// The built-in names plus the program's own files, as `main.rs` will build them.
fn names_for(p: &Program) -> AssetNames {
    let mut n = AssetNames::builtin();
    for f in &p.files {
        match f.kind {
            FileKind::Picture => n.pictures.push((f.file.clone(), false)),
            FileKind::Sound => n.sounds.push(f.file.clone()),
        }
    }
    n
}
/// Every frame's output for `frames` frames of 1/60 s, holding `keys` for `held` frames starting at
/// frame 1 (frame 0 only runs the top-level lines; event blocks start listening after it).
fn frames(src: &str, frames: usize, keys: &[Key], held: usize) -> Vec<FrameOutput> {
    let p = compile(src).unwrap();
    let mut g = Game::with_names(&p, names_for(&p), Box::new(|| 0.0));
    (0..frames).map(|i| {
        let keys_down = if (1..=held).contains(&i) { keys.to_vec() } else { vec![] };
        g.frame(&FrameInput { dt: 1.0 / 60.0, keys_down, clicks: vec![] })
    }).collect()
}
fn picture_items(out: &FrameOutput) -> Vec<(f64, f64, bool)> {
    out.draw.iter().filter_map(|d| match d { DrawItem::Picture { x, y, flip, .. } => Some((*x, *y, *flip)), _ => None }).collect()
}
/// The message of the runtime error that ends the program's first frame.
fn runtime_error(src: &str) -> (usize, String) {
    let out = frames(src, 1, &[], 0).pop().unwrap();
    match out.state {
        GameState::Failed(e) => (e.line, e.message),
        other => panic!("expected an error, got {other:?}"),
    }
}

#[test]
fn a_picture_is_drawn_in_its_box() {
    // centre (80, 48), box 64; just made, so not moving: no bob, no flip
    let out = frames("hero = picture knight at 3, 2 size 2", 1, &[], 0).pop().unwrap();
    let knight = AssetNames::builtin().picture("knight").unwrap();
    assert!(out.draw.contains(&DrawItem::Picture { x: 80.0, y: 48.0, side: 64.0, picture: knight, flip: false }));
}
#[test]
fn a_moving_character_bobs_and_faces_left() {
    let src = "hero = picture knight at 10, 8\nwhen left key\n    move hero left 1";
    let outs = frames(src, 30, &[Key::Left], 30); // half a second holding left
    let ys: Vec<f64> = outs.iter().map(|o| picture_items(o)[0].1).collect();
    assert!(ys.contains(&238.0) && ys.contains(&240.0), "{ys:?}"); // row 8 is y 240; bob is 2 px up
    assert!(ys.iter().all(|y| *y == 238.0 || *y == 240.0));
    assert!(outs[1..].iter().all(|o| picture_items(o)[0].2), "facing left after the first move");
    assert!(!picture_items(&outs[0])[0].2, "not before it");
}
#[test]
fn a_still_character_stops_bobbing_after_a_fifth_of_a_second() {
    let src = "hero = picture knight at 10, 8\nwhen left key\n    move hero left 1";
    let outs = frames(src, 60, &[Key::Left], 1); // one press, then nothing
    for o in &outs[14..] { // from 0.25 s on, more than 0.2 s after the only move
        assert_eq!(picture_items(o)[0].1, 240.0);
        assert!(picture_items(o)[0].2, "still facing left");
    }
}
#[test]
fn a_character_that_has_not_moved_never_bobs_or_flips() {
    let outs = frames("hero = picture knight at 10, 8", 40, &[], 0);
    assert!(outs.iter().all(|o| picture_items(o)[0].1 == 240.0 && !picture_items(o)[0].2));
}
#[test]
fn moving_right_faces_right_again_and_up_down_keeps_the_facing() {
    let src = "hero = picture knight at 10, 8\nwhen left key\n    move hero left 1\nwhen right key\n    move hero right 1\nwhen up key\n    move hero up 1";
    let flip_after = |keys: &[Key]| picture_items(frames(src, 2, keys, 1).last().unwrap())[0].2;
    assert!(flip_after(&[Key::Left]));
    assert!(!flip_after(&[Key::Right]));
    assert!(!flip_after(&[Key::Up])); // a y-only move keeps the starting facing
}
#[test]
fn a_coin_never_bobs() {
    let outs = frames("c = picture coin at 10, 8\nforever\n    move c left 0.01", 40, &[], 0);
    assert!(outs.iter().all(|o| picture_items(o)[0].1 == 240.0 && !picture_items(o)[0].2));
}
#[test]
fn sounds_go_out_with_the_frame() {
    let src = "b = circle red\nplay sound coin\nplay music \"song.ogg\"";
    let p = compile(src).unwrap();
    let n = names_for(&p);
    let out = frames(src, 1, &[], 0).pop().unwrap();
    assert_eq!(out.sounds, vec![SoundCmd::Play(n.sound("coin").unwrap()), SoundCmd::Music(n.sound("song.ogg").unwrap())]);
}
#[test]
fn sounds_are_capped_per_frame() {
    // 12 different plays a frame, coin twice: each frame at most 8, no sound twice.
    let names = ["coin", "hit", "door", "step", "chop", "slash", "bell", "glass", "metal", "click", "select", "confirm", "coin"];
    let mut src = String::from("b = circle red\nforever\n");
    for n in names { src.push_str(&format!("    play sound {n}\n")); }
    let outs = frames(&src, 5, &[], 0);
    let n = AssetNames::builtin();
    let first_eight: Vec<SoundCmd> = names[..8].iter().map(|s| SoundCmd::Play(n.sound(s).unwrap())).collect();
    assert!(outs[0].sounds.is_empty(), "the forever block starts on the frame after the top-level lines");
    for o in &outs[1..] {
        assert!(o.sounds.len() <= 8);
        assert_eq!(o.sounds, first_eight);
        let mut seen = o.sounds.clone();
        seen.dedup();
        assert_eq!(seen.len(), o.sounds.len(), "no sound twice in a frame");
    }
}
#[test]
fn the_same_sound_goes_out_once_a_frame() {
    let out = frames("b = circle red\nplay sound coin\nplay sound coin\nplay sound coin", 1, &[], 0).pop().unwrap();
    assert_eq!(out.sounds, vec![SoundCmd::Play(AssetNames::builtin().sound("coin").unwrap())]);
}
#[test]
fn only_the_last_music_command_in_a_frame_counts() {
    let n = |p: &str| { let p = compile(p).unwrap(); names_for(&p) };
    let a = "b = circle red\nplay music \"a.ogg\"\nstop music\nplay music \"b.ogg\"";
    assert_eq!(frames(a, 1, &[], 0)[0].sounds, vec![SoundCmd::Music(n(a).sound("b.ogg").unwrap())]);
    let b = "b = circle red\nplay music \"a.ogg\"\nstop music";
    assert_eq!(frames(b, 1, &[], 0)[0].sounds, vec![SoundCmd::StopMusic]);
}
#[test]
fn stop_also_stops_the_music() {
    let outs = frames("b = circle red\nplay sound coin\nstop", 3, &[], 0);
    let coin = AssetNames::builtin().sound("coin").unwrap();
    assert_eq!(outs[0].state, GameState::Stopped);
    assert_eq!(outs[0].sounds, vec![SoundCmd::Play(coin), SoundCmd::StopMusic]);
    assert!(outs[1].sounds.is_empty() && outs[2].sounds.is_empty(), "a stopped game is silent");
}
#[test]
fn a_runtime_error_stops_the_music() {
    let outs = frames("b = circle red\nplay music \"song.ogg\"\nmove b left \"far\"", 2, &[], 0);
    assert!(matches!(outs[0].state, GameState::Failed(_)));
    assert_eq!(outs[0].sounds, vec![SoundCmd::StopMusic]);
    assert!(outs[1].sounds.is_empty());
}
#[test]
fn picture_of_reads_and_sets_the_picture() {
    let src = "hero = picture knight\nprint picture of hero\npicture of hero = \"slime\"\nprint picture of hero";
    let out = frames(src, 1, &[], 0).pop().unwrap();
    assert_eq!(out.printed, vec!["knight".to_string(), "slime".to_string()]);
    let slime = AssetNames::builtin().picture("slime").unwrap();
    assert!(out.draw.iter().any(|d| matches!(d, DrawItem::Picture { picture, .. } if *picture == slime)));
    // an own file works too, once the program names it
    let out = frames("hero = picture \"mine.png\"\nprint picture of hero", 1, &[], 0).pop().unwrap();
    assert_eq!(out.printed, vec!["mine.png".to_string()]);
}
#[test]
fn picture_properties_on_the_wrong_thing_teach() {
    let (line, m) = runtime_error("ball = circle red\nprint picture of ball");
    assert_eq!((line, m.as_str()), (2, "Only a picture has `picture of`, like `chest = picture chest`."));
    let (_, m) = runtime_error("ball = circle red\npicture of ball = \"slime\"");
    assert_eq!(m, "Only a picture has `picture of`, like `chest = picture chest`.");
    let (_, m) = runtime_error("hero = picture knight\nprint colour of hero");
    assert_eq!(m, "A picture keeps its own colours, so it has no `colour of`.");
    let (_, m) = runtime_error("hero = picture knight\ncolour of hero = red");
    assert_eq!(m, "A picture keeps its own colours, so it has no `colour of`.");
    let (_, m) = runtime_error("hero = picture knight\npicture of hero = 5");
    assert_eq!(m, "`picture of` needs a picture name in quotes, like `picture of hero = \"slime\"`.");
    let (_, m) = runtime_error("hero = picture knight\npicture of hero = \"nope\" + \".png\"");
    assert_eq!(m, "Monsoon doesn't know the picture \"nope.png\". Use a built-in picture like \"knight\", or a picture file your program names in quotes, like `picture \"hero.png\"`.");
    let (_, m) = runtime_error("print picture of 7");
    assert_eq!(m, "`picture of` needs a shape, like `ball = circle red`, but this is a number.");
}
#[test]
fn a_removed_picture_says_so() {
    let (line, m) = runtime_error("hero = picture knight\nremove hero\nmove hero left 1");
    assert_eq!((line, m.as_str()), (3, "That picture has been removed from the game."));
}
#[test]
fn a_picture_prints_as_a_picture() {
    let out = frames("print picture knight", 1, &[], 0).pop().unwrap();
    assert_eq!(out.printed, vec!["a picture".to_string()]);
}
#[test]
fn a_bare_picture_line_is_a_game_and_is_drawn() {
    let out = frames("picture key at 3, 3", 1, &[], 0).pop().unwrap();
    let key = AssetNames::builtin().picture("key").unwrap();
    assert!(out.draw.contains(&DrawItem::Picture { x: 80.0, y: 80.0, side: 32.0, picture: key, flip: false }));
}
#[test]
fn a_picture_is_touched_and_clicked_by_its_whole_box() {
    // size 2 at 5, 5 covers 4..6; a size-1 square at 6.4 spans 5.9..6.9 and overlaps it, at 6.6 it does not
    let src = "hero = picture knight at 5, 5 size 2\nwall = square red at 6.4, 5\nwhen hero touches wall\n    print \"hit\"";
    let outs = frames(src, 3, &[], 0);
    assert!(outs.iter().any(|o| o.printed == vec!["hit".to_string()]));
    let apart = src.replace("6.4", "6.6");
    assert!(frames(&apart, 3, &[], 0).iter().all(|o| o.printed.is_empty()));
    let p = compile("hero = picture knight at 5, 5 size 2\nwhen hero is clicked\n    print \"clicked\"").unwrap();
    let mut g = Game::with_names(&p, names_for(&p), Box::new(|| 0.0));
    g.frame(&FrameInput { dt: 1.0 / 60.0, ..Default::default() });
    // the box covers tiles 4..6, which is pixels 112..176 across; (120, 120) is near its corner
    let out = g.frame(&FrameInput { dt: 1.0 / 60.0, keys_down: vec![], clicks: vec![(120.0, 120.0)] });
    assert_eq!(out.printed, vec!["clicked".to_string()]);
    let out = g.frame(&FrameInput { dt: 1.0 / 60.0, keys_down: vec![], clicks: vec![(100.0, 100.0)] });
    assert!(out.printed.is_empty(), "outside the box");
}

#[test]
fn a_bare_picture_line_is_a_statement_not_a_hidden_name() {
    use monsoon::{ast::StmtKind, parser::parse};
    let p = parse("picture key at 3, 3").unwrap();
    assert!(matches!(p.body[0].kind, StmtKind::PictureLine(_)));
    let program = compile("picture key at 3, 3").unwrap();
    assert!(program.global_names.is_empty(), "{:?}", program.global_names);
}
#[test]
fn the_new_ops_show_in_the_listing() {
    let p = compile("hero = picture knight at 3, 2 size 2\nplay sound coin\nplay music \"a.ogg\"\nstop music").unwrap();
    let text = monsoon::bytecode::listing(&p);
    for want in ["make picture \"knight\"", "play sound \"coin\"", "play music \"a.ogg\"", "stop music"] {
        assert!(text.contains(want), "{want}\n{text}");
    }
}

// ---- built-in names written in the wrong way ----

fn err_at(src: &str) -> (usize, String) { let e = compile(src).err().expect("should not compile"); (e.line, e.message) }

#[test]
fn a_built_in_picture_name_in_quotes_says_to_drop_the_quotes() {
    let want = "`knight` is a built-in picture, so write it without quotes, like `picture knight`.".to_string();
    assert_eq!(err_at("hero = picture \"knight\""), (1, want.clone()));
    assert_eq!(err_at("b = circle red\nhero = picture \"knight\""), (2, want));
    assert_eq!(compile("hero = picture \"knight\"").err().unwrap().try_instead, None);
}
#[test]
fn a_built_in_sound_name_in_quotes_says_to_drop_the_quotes() {
    assert_eq!(
        err_at("b = circle red\nplay sound \"coin\""),
        (2, "`coin` is a built-in sound, so write it without quotes, like `play sound coin`.".to_string())
    );
    // Music has no built-in names, and other quoted words keep the file-type message.
    assert_eq!(err("b = circle red\nplay music \"coin\""), "Monsoon can only play WAV and OGG sounds. Save coin as a .wav or .ogg file and use that.");
    assert_eq!(err("hero = picture \"zebra\""), "Monsoon can only use PNG pictures. Save zebra as a .png file and use that.");
}
#[test]
fn picture_of_without_quotes_says_to_use_quotes() {
    assert_eq!(
        err_at("hero = picture knight\npicture of hero = rat"),
        (2, "After `picture of`, put the picture's name in quotes, like `picture of hero = \"rat\"`.".to_string())
    );
    assert_eq!(
        err("hero = picture knight\npicture of hero = heart"),
        "After `picture of`, put the picture's name in quotes, like `picture of hero = \"heart\"`."
    );
}
#[test]
fn picture_of_with_a_variable_still_works() {
    assert!(compile("hero = picture knight\np = \"rat\"\npicture of hero = p").is_ok());
    assert!(compile("hero = picture knight\npicture of hero = \"rat\"").is_ok());
}
