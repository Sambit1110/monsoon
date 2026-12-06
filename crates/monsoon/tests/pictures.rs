use monsoon::compile::compile;
use monsoon::bytecode::{FileKind, FileUse};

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
