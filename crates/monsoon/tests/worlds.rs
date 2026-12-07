use monsoon::{
    bytecode::{FileKind, FileUse},
    compile::compile,
};

mod common;
use common::run_src;

fn err(src: &str) -> (usize, String) {
    let e = compile(src).err().expect("should not compile");
    assert!(e.try_instead.is_none(), "unexpected Try line: {:?}", e.try_instead);
    (e.line, e.message)
}

const LEGEND: &str = "T is tree, solid\n~ is water, solid\nc is coin\n@ is hero, picture knight\n";

const MAP: &str = "world
    TTTTTTTTTTTTTTTT
    T..c......~~...T
    T..@...........T
    TTTTTTTTTTTTTTTT
";

#[test]
fn map_and_legend_compile() {
    let p = compile(&format!("{LEGEND}{MAP}")).unwrap();
    assert!(p.is_game);
    let w = p.world.expect("a world");
    assert_eq!((w.areas[0].width, w.areas[0].height), (16, 4));
    assert_eq!(w.groups.len(), 4);
    let names: Vec<&str> = w.groups.iter().map(|g| g.name.as_str()).collect();
    assert_eq!(names, ["tree", "water", "coin", "hero"]);
    let t = w.areas[0].tiles.iter().find(|t| t.x == 4 && t.y == 3).unwrap();
    let g = &w.groups[t.group as usize];
    assert_eq!(g.name, "hero");
    assert!(g.single);
    assert_eq!(g.picture, "knight");
    assert!(!g.solid);
    assert_eq!(p.global_names[g.slot as usize], "hero");
    let tree = &w.groups[0];
    assert!(tree.solid && !tree.single);
    assert_eq!(tree.picture, "tree");
    assert_eq!(w.areas[0].tiles.len(), 40);
}

#[test]
fn a_program_without_a_world_has_none() {
    assert!(compile("hero = picture knight").unwrap().world.is_none());
}

#[test]
fn rows_of_different_lengths_and_leading_spaces() {
    let src = "T is tree\nworld\n    TTTT\n      T\n";
    let w = compile(src).unwrap().world.unwrap();
    assert_eq!((w.areas[0].width, w.areas[0].height), (4, 2));
    assert!(w.areas[0].tiles.iter().any(|t| t.x == 3 && t.y == 2));
    assert_eq!(w.areas[0].tiles.len(), 5);
}

#[test]
fn dots_and_blank_lines_are_empty() {
    let src = "T is tree\nworld\n    T.T\n\n    ...\n";
    let w = compile(src).unwrap().world.unwrap();
    assert_eq!((w.areas[0].width, w.areas[0].height), (3, 2));
    assert_eq!(w.areas[0].tiles.len(), 2);
}

#[test]
fn the_map_can_come_before_the_legend() {
    let src = "world\n    TT\nT is tree\nprint 1\n";
    assert!(compile(src).is_ok());
}

#[test]
fn map_two() {
    let src = "T is tree\nworld\n    T\nworld\n    T\n";
    assert_eq!(err(src), (4, "A program can have only one `world`.".into()));
}

#[test]
fn map_empty() {
    assert_eq!(
        err("world\nprint 1\n"),
        (1, "A `world` needs rows of map under it, indented, like `    TTTT`.".into())
    );
    assert_eq!(
        err("T is tree\nworld\n"),
        (2, "A `world` needs rows of map under it, indented, like `    TTTT`.".into())
    );
}

#[test]
fn map_hash() {
    let src = "T is tree\nworld\n    TT\n    T#\n";
    assert_eq!(
        err(src),
        (4, "`#` starts a note in Monsoon, so row 2 of the map can't use it. Use another character, like `W` for a wall.".into())
    );
}

#[test]
fn map_digit() {
    let src = "T is tree\nworld\n    TT\n    T5\n";
    assert_eq!(
        err(src),
        (4, "Row 2 of the map has `5`. Digits are for doors between areas, so use another character.".into())
    );
}

#[test]
fn map_char() {
    let src = "T is tree\nworld\n    TT\n    Té\n";
    assert_eq!(
        err(src),
        (4, "Row 2 of the map has `é`, which isn't on an ordinary keyboard. Use a letter or a symbol like `~` or `*`.".into())
    );
    let src = "T is tree\nworld\n    T\tT\n";
    assert_eq!(
        err(src),
        (3, "Row 1 of the map has `tab`, which isn't on an ordinary keyboard. Use a letter or a symbol like `~` or `*`.".into())
    );
}

#[test]
fn map_row_indent() {
    let src = "T is tree\nworld\n    TT\n  TT\n";
    assert_eq!(
        err(src),
        (4, "Row 2 of the map starts further left than the first row. Every row must start in the same column as the first.".into())
    );
}

#[test]
fn the_first_map_mistake_in_source_order_wins() {
    let src = "T is tree\nworld\n    T5\n    T#\n";
    assert_eq!(err(src).0, 3);
}

#[test]
fn legend_missing_names_the_first_row() {
    let src = "T is tree\nworld\n    TT\n    TW\n    WW\n";
    assert_eq!(
        err(src),
        (4, "Row 2 of the map uses `W`, but no line says what it is. Add a line like `W is tree, solid`.".into())
    );
}

#[test]
fn legend_no_map() {
    assert_eq!(
        err("@ is hero, picture knight\nprint 1\n"),
        (1, "`@ is hero` says what `@` means in a map, but this program has no `world`.".into())
    );
}

#[test]
fn legend_twice() {
    let src = "T is tree\nprint 1\nT is bush\nworld\n    T\n";
    assert_eq!(
        err(src),
        (3, "`T` already has a line saying what it is, on line 1.".into())
    );
}

#[test]
fn legend_shape() {
    let src = "T is tree\nworld\n    T\nx is 5\n";
    assert_eq!(
        err(src),
        (4, "A legend line looks like `T is tree, solid` or `@ is hero, picture knight`.".into())
    );
    let src = "T is tree, solid, solid\nworld\n    T\n";
    assert_eq!(err(src).1, "A legend line looks like `T is tree, solid` or `@ is hero, picture knight`.");
    let src = "T is tree, big\nworld\n    T\n";
    assert_eq!(err(src).1, "A legend line looks like `T is tree, solid` or `@ is hero, picture knight`.");
    let src = "~ is\nworld\n    ~\n";
    assert_eq!(err(src).1, "A legend line looks like `T is tree, solid` or `@ is hero, picture knight`.");
}

#[test]
fn a_loose_is_line_is_only_a_legend_shape_error_with_a_world() {
    let (line, message) = err("x is 5\n");
    assert_eq!(line, 1);
    assert!(!message.starts_with("A legend line"), "{message}");
}

#[test]
fn legend_char() {
    let m = "`.` and spaces are empty ground, `#` starts a note, and digits are for doors.";
    let src = ". is grass\nworld\n    T\n";
    assert_eq!(err(src), (1, format!("`.` can't be used in a map: {m}")));
    let src = "5 is grass\nworld\n    T\n";
    assert_eq!(err(src), (1, format!("`5` can't be used in a map: {m}")));
}

#[test]
fn legend_needs_a_picture() {
    let src = "@ is player\nworld\n    @\n";
    assert_eq!(
        err(src),
        (1, "`player` isn't a built-in picture, so say which picture to use, like `@ is player, picture knight`.".into())
    );
    // `hero` is two edits from `heart`, which is too far to suggest.
    assert_eq!(
        err("@ is hero\nworld\n    @\n"),
        (1, "`hero` isn't a built-in picture, so say which picture to use, like `@ is hero, picture knight`.".into())
    );
}

#[test]
fn legend_did_you_mean() {
    let src = "T is tre\nworld\n    T\n";
    assert_eq!(
        err(src),
        (1, "Monsoon has no built-in picture called `tre`. Did you mean `tree`?".into())
    );
}

#[test]
fn legend_pictures_are_checked_like_pictures() {
    assert_eq!(
        err("@ is hero, picture zebra\nworld\n    @\n").1,
        "Monsoon has no built-in picture called `zebra`. To use your own picture, write its file name in quotes, like `picture \"zebra.png\"`."
    );
    assert_eq!(
        err("@ is hero, picture \"hero.jpg\"\nworld\n    @\n").1,
        "Monsoon can only use PNG pictures. Save hero.jpg as a .png file and use that."
    );
    assert_eq!(
        err("@ is hero, picture \"knight\"\nworld\n    @\n").1,
        "`knight` is a built-in picture, so write it without quotes, like `picture knight`."
    );
}

#[test]
fn group_set() {
    let src = "c is coin\nworld\n    c\ncoin = 5\n";
    assert_eq!(
        err(src),
        (4, "`coin` is a group from the map's legend, so it can't be set to something else. Use another name.".into())
    );
}

#[test]
fn legend_names_are_known_before_line_one() {
    let src = "print 1\nc is coin\nworld\n    c\nwhen coin touches edge\n    print 2\n";
    let p = compile(src).unwrap();
    assert_eq!(p.global_names, ["coin"]);
    assert!(p.events.len() == 1);
}

#[test]
fn ground_what() {
    let m = "`ground` needs a picture name or a PNG file in quotes, like `ground dirt` or `ground \"sand.png\"`.";
    assert_eq!(err("ground 5\n"), (1, m.into()));
    assert_eq!(err("ground\n"), (1, m.into()));
}

#[test]
fn ground_compiles_and_opens_a_window() {
    let p = compile("ground dirt\n").unwrap();
    assert!(p.is_game);
    assert!(p.world.is_none());
    assert!(monsoon::bytecode::listing(&p).contains("ground \"dirt\""));
    assert_eq!(
        err("ground zebra\n").1,
        "Monsoon has no built-in picture called `zebra`. To use your own picture, write its file name in quotes, like `picture \"zebra.png\"`."
    );
}

#[test]
fn legend_file_is_a_file_use() {
    let src = "@ is hero, picture \"hero.png\"\nT is tree\nground \"sand.png\"\nworld\n    @T\n";
    let p = compile(src).unwrap();
    assert_eq!(
        p.files,
        vec![
            FileUse { kind: FileKind::Picture, file: "hero.png".into(), line: 1 },
            FileUse { kind: FileKind::Picture, file: "sand.png".into(), line: 3 },
        ]
    );
    let w = p.world.unwrap();
    assert_eq!(w.groups[0].picture, "hero.png");
}

#[test]
fn old_names_still_work() {
    let (shown, _) = run_src("arrow = 3\nkeys = 2\na = 5\nprint arrow + keys + a\n", &[]);
    assert_eq!(shown, ["10"]);
}

#[test]
fn the_new_words_cannot_be_names() {
    for w in [
        "world", "solid", "ground", "camera", "moves", "follows", "chases", "wanders", "stops",
        "speed", "that", "on", "screen",
    ] {
        let e = compile(&format!("{w} = 1\n")).err().unwrap_or_else(|| panic!("{w}"));
        assert_eq!(
            e.message,
            format!("`{w}` is a Monsoon word, so it can't be used as a name. Try another name, like `my_{w}`.")
        );
    }
}

#[test]
fn legend_letters_keep_their_case() {
    let src = "T is tree\nt is bush\nworld\n    Tt\n";
    let w = compile(src).unwrap().world.unwrap();
    assert_eq!(w.groups.iter().map(|g| g.name.as_str()).collect::<Vec<_>>(), ["tree", "bush"]);
    assert_eq!(w.areas[0].tiles.iter().map(|t| t.group).collect::<Vec<_>>(), [0, 1]);
}

#[test]
fn trailing_spaces_do_not_widen_the_map() {
    let src = "T is tree\nworld\n    TTT\n    TT  \n";
    let w = compile(src).unwrap().world.unwrap();
    assert_eq!((w.areas[0].width, w.areas[0].height), (3, 2));
}

const GROUP_SET_TEXT: &str = "`coin` is a group from the map's legend, so it can't be set to something else. Use another name.";

#[test]
fn group_set_for_each_in_loop_name() {
    let src = "c is coin\nworld\n    c\nfor each coin in list 1, 2\n    print coin\n";
    assert_eq!(err(src), (4, GROUP_SET_TEXT.into()));
}

#[test]
fn group_set_for_from_to_loop_name() {
    let src = "c is coin\nworld\n    c\nfor each coin from 1 to 3\n    print coin\n";
    assert_eq!(err(src), (4, GROUP_SET_TEXT.into()));
}

#[test]
fn group_set_to_block_input() {
    let src = "c is coin\nworld\n    c\nto spend with coin\n    print coin\n";
    assert_eq!(err(src), (4, GROUP_SET_TEXT.into()));
}

#[test]
fn legend_names_are_usable_at_top_level() {
    let src = "c is coin\n@ is hero, picture knight\nworld\n    c@\nprint coin\nmove hero right 1\nx of hero = 3\n";
    assert!(compile(src).is_ok(), "{:?}", compile(src).err());
}

#[test]
fn a_legend_named_key_teaches_another_name() {
    let src = "k is key\nworld\n    k\n";
    assert_eq!(
        err(src),
        (1, "`key` is a Monsoon word, so a group can't be called `key`. Use another name with the picture, like `k is gold_key, picture key`.".into())
    );
    assert!(compile("k is gold_key, picture key\nworld\n    k\n").is_ok());
}

#[test]
fn other_words_as_legend_names_keep_the_reserved_word_error() {
    assert_eq!(
        err("l is left\nworld\n    l\n").1,
        "`left` is a Monsoon word, so it can't be used as a name. Try another name, like `my_left`."
    );
}
