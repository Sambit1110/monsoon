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
