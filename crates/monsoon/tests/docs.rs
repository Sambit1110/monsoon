//! The docs stay true to Monsoon: pictures, pages and examples are checked here.

use monsoon::assets::*;
use std::path::PathBuf;

const REMAKE: &str = "Run `cargo run -p monsoon --example docs_pictures` to remake them.";

fn docs_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs")
}

fn read_doc(rel: &str) -> String {
    let path = docs_dir().join(rel);
    std::fs::read_to_string(&path).unwrap_or_else(|_| panic!("can't read docs/{rel}"))
}

#[test]
fn scaled_repeats_each_pixel() {
    // 2×1 picture: red, then half-transparent blue
    let p = Rgba { width: 2, height: 1, pixels: vec![255, 0, 0, 255, 0, 0, 255, 128] };
    let s = scaled(&p, 2);
    assert_eq!((s.width, s.height), (4, 2));
    assert_eq!(
        s.pixels,
        vec![
            255, 0, 0, 255, 255, 0, 0, 255, 0, 0, 255, 128, 0, 0, 255, 128, //
            255, 0, 0, 255, 255, 0, 0, 255, 0, 0, 255, 128, 0, 0, 255, 128,
        ]
    );
}

#[test]
fn every_built_in_picture_has_a_docs_image() {
    let missing: Vec<&str> = BUILTIN_PICTURES
        .iter()
        .copied()
        .filter(|name| !docs_dir().join("pictures").join(format!("{name}.png")).is_file())
        .collect();
    assert!(missing.is_empty(), "docs/pictures has no image of: {}. {REMAKE}", missing.join(", "));
}

#[test]
fn there_are_no_stray_docs_images() {
    let mut stray = Vec::new();
    for entry in std::fs::read_dir(docs_dir().join("pictures")).expect("docs/pictures exists") {
        let name = entry.unwrap().file_name().to_string_lossy().into_owned();
        let known = name.strip_suffix(".png").is_some_and(|n| BUILTIN_PICTURES.contains(&n));
        if !known {
            stray.push(name);
        }
    }
    assert!(stray.is_empty(), "docs/pictures has files that aren't built-in pictures: {}", stray.join(", "));
}

#[test]
fn docs_images_match_the_embedded_pictures() {
    let assets = Assets::builtin();
    for (i, name) in BUILTIN_PICTURES.iter().enumerate() {
        let bytes = std::fs::read(docs_dir().join("pictures").join(format!("{name}.png")))
            .unwrap_or_else(|_| panic!("docs/pictures/{name}.png is missing. {REMAKE}"));
        let file = decode_picture(&bytes).unwrap_or_else(|_| panic!("docs/pictures/{name}.png is broken. {REMAKE}"));
        assert!(
            file == scaled(&assets.pictures[i], DOCS_PICTURE_SCALE),
            "docs/pictures/{name}.png doesn't match the built-in picture. {REMAKE}"
        );
    }
}

#[test]
fn the_built_ins_page_shows_every_picture_and_sound() {
    let page = read_doc("built-ins.md");
    for name in BUILTIN_PICTURES {
        assert!(page.contains(&format!("src=\"pictures/{name}.png\"")), "built-ins.md has no picture of `{name}`");
        assert!(page.contains(&format!("<code>{name}</code>")), "built-ins.md doesn't name `{name}`");
    }
    for name in BUILTIN_SOUNDS {
        assert!(page.contains(&format!("`{name}`")), "built-ins.md doesn't list the sound `{name}`");
    }
    for name in monsoon::tokens::COLOURS {
        assert!(page.contains(&format!("`{name}`")), "built-ins.md doesn't list the colour `{name}`");
    }
}

/// Every ```monsoon fenced block in a Markdown file, with its 1-based start line.
fn monsoon_blocks(markdown: &str) -> Vec<(usize, String)> {
    enum State {
        Outside,
        Monsoon(usize, String),
        Other,
    }
    let mut blocks = Vec::new();
    let mut state = State::Outside;
    for (i, line) in markdown.lines().enumerate() {
        let fence = line.trim_start().starts_with("```");
        state = match state {
            State::Outside if line.trim() == "```monsoon" => State::Monsoon(i + 1, String::new()),
            State::Outside if fence => State::Other,
            State::Outside => State::Outside,
            State::Monsoon(start, text) if fence => {
                blocks.push((start, text));
                State::Outside
            }
            State::Monsoon(start, mut text) => {
                text.push_str(line);
                text.push('\n');
                State::Monsoon(start, text)
            }
            State::Other if fence => State::Outside,
            State::Other => State::Other,
        };
    }
    blocks
}

fn read_repo(rel: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..").join(rel);
    std::fs::read_to_string(&path).unwrap_or_else(|_| panic!("can't read {rel}"))
}

#[test]
fn monsoon_blocks_finds_fenced_code() {
    let md = "Intro\n```monsoon\nprint 1\n```\n```bash\nmonsoon run a.mon\n```\n```text\n1\n```\n";
    assert_eq!(monsoon_blocks(md), vec![(2, "print 1\n".to_string())]);
}

#[test]
fn every_monsoon_block_in_the_docs_checks() {
    let mut problems = Vec::new();
    for file in ["README.md", "docs/games.md", "docs/built-ins.md"] {
        for (line, block) in monsoon_blocks(&read_repo(file)) {
            if let Err(e) = monsoon::compile::check_source(&block) {
                problems.push(format!("{file}, the block on line {line}: {e:?}"));
            }
        }
    }
    assert!(problems.is_empty(), "these docs examples don't check:\n{}", problems.join("\n"));
}

#[test]
fn the_guide_teaches_every_game_word() {
    let guide = read_doc("games.md");
    let code: String = monsoon_blocks(&guide).into_iter().map(|(_, b)| b).collect();
    let words: Vec<&str> = code.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').collect();
    let missing: Vec<&str> = monsoon::tokens::GAME_WORDS
        .iter()
        .copied()
        .filter(|w| !words.contains(w) && !guide.contains(&format!("`{w}`")))
        .collect();
    assert!(missing.is_empty(), "docs/games.md never teaches: {}", missing.join(", "));
}

#[test]
fn the_readme_does_not_call_games_unreleased() {
    let readme = read_repo("README.md");
    for phrase in ["isn't released yet", "can't run them"] {
        assert!(!readme.contains(phrase), "README.md still says games are unreleased: \"{phrase}\"");
    }
}

#[test]
fn the_readme_links_the_guide_and_built_ins() {
    let readme = read_repo("README.md");
    assert!(readme.contains("](docs/games.md)"), "README.md doesn't link the games guide");
    assert!(readme.contains("](docs/built-ins.md)"), "README.md doesn't link the built-ins page");
}

#[test]
fn there_are_release_notes_for_this_version() {
    let version = env!("CARGO_PKG_VERSION");
    let notes = read_doc(&format!("releases/{version}.md"));
    assert!(notes.contains(&format!("Monsoon {version}")), "the release notes don't name version {version}");
}

#[test]
fn every_game_in_the_docs_runs_a_second_without_stopping() {
    use monsoon::{assets::AssetNames, game::*};
    let mut problems = Vec::new();
    for file in ["README.md", "docs/games.md", "docs/built-ins.md"] {
        for (line, block) in monsoon_blocks(&read_repo(file)) {
            // own picture and sound files aren't there to load in a test
            if [".png\"", ".wav\"", ".ogg\""].iter().any(|f| block.contains(f)) {
                continue;
            }
            let Ok(program) = monsoon::compile::compile(&block) else { continue };
            if !program.is_game {
                continue;
            }
            let mut game = Game::with_names(&program, AssetNames::builtin(), Box::new(|| 0.0));
            for frame in 0..60 {
                let dt = if frame == 0 { 0.0 } else { 1.0 / 60.0 };
                let out = game.frame(&FrameInput { dt, keys_down: vec![], clicks: vec![] });
                if matches!(out.state, GameState::Failed(_) | GameState::Stopped) {
                    problems.push(format!("{file}, the block on line {line}: {:?} on frame {frame}", out.state));
                    break;
                }
            }
        }
    }
    assert!(problems.is_empty(), "these docs games stop or fail in their first second:\n{}", problems.join("\n"));
}

#[test]
fn the_docs_say_what_the_code_does() {
    let guide = read_doc("games.md");
    let built_ins = read_doc("built-ins.md");
    let notes = read_doc("releases/0.2.0.md");
    let readme = read_repo("README.md");
    // things the docs must say
    for (doc, name, phrase) in [
        (&guide, "games.md", "The hero is the thing that `moves with arrow keys`"),
        (&readme, "README.md", "Doors carry the thing that `moves with arrow keys`"),
        (&guide, "games.md", "already touching the edge"),
        (&guide, "games.md", "in a `talks to` block"),
    ] {
        assert!(doc.contains(phrase), "{name} should say: {phrase}");
    }
    // things that aren't true
    for (doc, name, phrase) in [
        (&guide, "games.md", "face the way they go"),
        (&built_ins, "built-ins.md", "face the way they are going"),
        (&guide, "games.md", "sets what's under everything"),
        (&guide, "games.md", "moves and has events"),
        (&notes, "releases/0.2.0.md", "the keys, the mouse"),
        (&notes, "releases/0.2.0.md", "like `size`"),
    ] {
        assert!(!doc.contains(phrase), "{name} says something that isn't true: {phrase}");
    }
}

#[test]
fn the_readme_opens_with_the_game_and_its_code() {
    let readme = read_repo("README.md");
    let game = read_repo("examples/games/knight-and-slime.mon");
    assert!(readme.starts_with(
        "# Monsoon\n\nMonsoon is a simple programming language for you my pookies (oh and you can make games with it too)\n"
    ));
    let (_, first_block) = monsoon_blocks(&readme).into_iter().next().expect("a monsoon block");
    assert_eq!(first_block.trim_end(), game.trim_end(), "the first monsoon block is the knight and slime game");
}

#[test]
fn the_readme_compares_with_python() {
    let readme = read_repo("README.md");
    assert!(readme.contains("### The same game in Python"));
    let start = readme.find("```python\n").expect("a python block") + "```python\n".len();
    let python = &readme[start..start + readme[start..].find("```").unwrap()];
    for must in ["import pygame", "pygame.event.get()", "clock.tick("] {
        assert!(python.contains(must), "the Python version has `{must}`");
    }
}

#[test]
fn the_vscode_listing_has_a_real_screenshot() {
    let listing = read_repo("editors/vscode/README.md");
    assert!(!listing.contains("Screenshot coming soon"));
    assert!(listing.contains("https://raw.githubusercontent.com/Sambit1110/monsoon/main/docs/media/vscode.png"));
    let png = std::fs::read(docs_dir().join("media/vscode.png")).expect("docs/media/vscode.png");
    assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
}

#[test]
fn the_python_version_is_the_same_game_and_counted_honestly() {
    let readme = read_repo("README.md");
    let start = readme.find("```python\n").expect("a python block") + "```python\n".len();
    let python = &readme[start..start + readme[start..].find("```").unwrap()];
    // Monsoon's screen is 20 by 15 tiles, things move 3 tiles a second, and the knight stays on the screen.
    for must in ["(20 * TILE, 15 * TILE)", "* 3 * dt", "pygame.math.clamp(hero.x", "pygame.math.clamp(hero.y"] {
        assert!(python.contains(must), "the Python version has `{must}`");
    }
    let count = |code: &str, note: &str| {
        code.lines().filter(|l| !l.trim().is_empty() && !l.trim_start().starts_with(note)).count()
    };
    let game = read_repo("examples/games/knight-and-slime.mon");
    let claim = format!("It is {} lines to Monsoon's {}", count(python, "#"), count(&game, "#"));
    assert!(readme.contains(&claim), "README should say: {claim}");
    assert!(readme.contains("Save it as `knight-and-slime.mon`"));
}
