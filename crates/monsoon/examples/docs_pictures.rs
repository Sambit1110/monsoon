//! Developer-only: writes `docs/pictures/<name>.png`, a crisp bigger copy of every
//! built-in picture, for the docs. Run it after changing the built-in pack:
//! `cargo run -p monsoon --example docs_pictures`.

use image::{ColorType, ImageEncoder, codecs::png::PngEncoder};
use monsoon::assets::{Assets, BUILTIN_PICTURES, DOCS_PICTURE_SCALE, scaled};
use std::path::PathBuf;

fn main() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/pictures");
    std::fs::create_dir_all(&dir).expect("can make docs/pictures");
    let assets = Assets::builtin();
    for (name, picture) in BUILTIN_PICTURES.iter().zip(&assets.pictures) {
        let big = scaled(picture, DOCS_PICTURE_SCALE);
        let mut bytes = Vec::new();
        PngEncoder::new(&mut bytes)
            .write_image(&big.pixels, big.width, big.height, ColorType::Rgba8)
            .expect("can encode a PNG");
        let path = dir.join(format!("{name}.png"));
        std::fs::write(&path, bytes).expect("can write the picture");
        println!("wrote docs/pictures/{name}.png ({} x {})", big.width, big.height);
    }
}
