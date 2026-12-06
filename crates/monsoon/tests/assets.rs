use monsoon::assets::*;

#[test]
fn every_builtin_picture_is_sixteen_pixels_square() {
    let a = Assets::builtin();
    assert_eq!(a.pictures.len(), BUILTIN_PICTURES.len());
    for (i, p) in a.pictures.iter().enumerate() {
        assert_eq!((p.width, p.height), (16, 16), "{}", BUILTIN_PICTURES[i]);
    }
}
#[test]
fn the_names_the_design_needs_are_built_in() {
    let n = AssetNames::builtin();
    for name in ["knight", "old_man", "slime", "coin", "tree", "rock", "water", "chest", "key", "heart", "potion", "sign", "door", "wall", "bat", "ghost", "villager", "wizard", "princess", "sword", "grass"] {
        assert!(n.picture(name).is_some(), "{name}");
    }
    for name in ["coin", "hit"] {
        assert!(n.sound(name).is_some(), "{name}");
    }
}
#[test]
fn characters_animate_and_things_do_not() {
    let n = AssetNames::builtin();
    let animated = |name: &str| n.pictures[n.picture(name).unwrap().0 as usize].1;
    assert!(animated("knight") && animated("slime") && animated("bat"));
    assert!(!animated("coin") && !animated("tree") && !animated("chest"));
}
#[test]
fn every_builtin_sound_decodes() {
    let a = Assets::builtin();
    assert_eq!(a.sounds.len(), BUILTIN_SOUNDS.len());
    for (i, bytes) in a.sounds.iter().enumerate() {
        assert_eq!(check_sound(bytes), Ok(()), "{}", BUILTIN_SOUNDS[i]);
    }
}
#[test]
fn the_pack_files_match_the_tables() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let mut pictures: Vec<String> = std::fs::read_dir(dir.join("pictures")).unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    pictures.sort();
    let drawn = ["heart", "water", "rock"]; // drawn in code in assets.rs
    let mut want: Vec<String> = BUILTIN_PICTURES.iter().filter(|n| !drawn.contains(n)).map(|n| format!("{n}.png")).collect();
    want.sort();
    assert_eq!(pictures, want);
    let mut sounds: Vec<String> = std::fs::read_dir(dir.join("sounds")).unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    sounds.sort();
    let mut want: Vec<String> = BUILTIN_SOUNDS.iter().map(|n| format!("{n}.ogg")).collect();
    want.sort();
    assert_eq!(sounds, want);
}
#[test]
fn bad_picture_bytes_are_refused() {
    assert_eq!(decode_picture(b""), Err(AssetError::Broken));
    assert_eq!(decode_picture(b"hello, I am a text file"), Err(AssetError::Broken));
    let mut png = Vec::new(); // a valid 10000 x 1 PNG header is enough to refuse by size
    png.extend_from_slice(b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR\x00\x00\x27\x10\x00\x00\x00\x01\x08\x06\x00\x00\x00");
    png.extend_from_slice(&[0x78, 0xde, 0xb4, 0x0b]); // the IHDR CRC
    assert_eq!(decode_picture(&png), Err(AssetError::TooBig { width: 10000, height: 1 }));
}
#[test]
fn bad_sound_bytes_are_refused() {
    assert_eq!(check_sound(b""), Err(AssetError::Broken));
    assert_eq!(check_sound(b"ID3\x03\x00 this is an mp3, not a wav"), Err(AssetError::Broken));
}
#[test]
fn sounds_with_a_silly_sample_rate_are_refused() {
    let wav = |rate: u32| {
        let mut b = Vec::new();
        b.extend_from_slice(b"RIFF");
        b.extend_from_slice(&40u32.to_le_bytes());
        b.extend_from_slice(b"WAVEfmt ");
        b.extend_from_slice(&16u32.to_le_bytes());
        b.extend_from_slice(&1u16.to_le_bytes());
        b.extend_from_slice(&1u16.to_le_bytes());
        b.extend_from_slice(&rate.to_le_bytes());
        b.extend_from_slice(&(rate * 2).to_le_bytes());
        b.extend_from_slice(&2u16.to_le_bytes());
        b.extend_from_slice(&16u16.to_le_bytes());
        b.extend_from_slice(b"data");
        b.extend_from_slice(&4u32.to_le_bytes());
        b.extend_from_slice(&[1, 0, 2, 0]);
        b
    };
    assert_eq!(check_sound(&wav(1)), Err(AssetError::Broken));
    assert_eq!(check_sound(&wav(1_000_000)), Err(AssetError::Broken));
    assert_eq!(check_sound(&wav(8000)), Ok(()));
}
#[test]
fn own_files_get_numbers_after_the_builtins() {
    let mut a = Assets::builtin();
    let png = std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/pictures/coin.png")).unwrap();
    let id = a.add_picture_file("art/hero.png", &png).unwrap();
    assert_eq!(id.0 as usize, BUILTIN_PICTURES.len());
    assert_eq!(a.add_picture_file("art/hero.png", &png).unwrap(), id);
    assert_eq!(a.names.picture("art/hero.png"), Some(id));
    assert_eq!(a.names.pictures[id.0 as usize].1, false);
}
