# Notice

This crate is a small copy of [quad-snd](https://github.com/not-fl3/quad-snd)
0.2.8 by not-fl3 (Fedor Logachev) and contributors, used under the MIT or
Apache-2.0 licence (see `LICENSE-MIT` and `LICENSE-APACHE`). quad-snd 0.2.8
reads its attribution from sokol_audio, audir and uni-snd, as its own README says.

The quad-snd 0.2.8 package on crates.io ships no licence files, so the two
files here hold the standard MIT and Apache-2.0 texts, with the MIT copyright
line naming "not-fl3 and contributors".

## What was changed

- Renamed to `monsoon-sound`, edition 2024, not published.
- Removed the Android (OpenSL ES), web and `audir-sles` backends.
- Linux: `quad-alsa-sys` is gone. `src/alsa_lib.rs` loads `libasound.so.2` at
  run time with `dlopen` and looks up the 20 `snd_pcm_*` functions that are
  used. Nothing is linked to ALSA, so the program starts on machines with no
  sound library. If the library, a function or the output device is missing,
  the context is silent.
- Every `panic!`, `assert!`, `unwrap()` and `expect()` in device setup, in the
  audio thread and in decoding is gone. A device that cannot be opened gives a
  silent context (`AudioContext::is_silent`). A sound that cannot be decoded
  gives a sound that plays nothing. Messages that were printed to the terminal
  are gone too.
- One `AudioContext` and one `Sound` type for all systems (they were repeated
  in each backend). `Playback`, `set_volume` and `delete` were removed;
  `Sound::play` returns nothing. `AudioContext::with_library` was added on
  Linux, and `is_silent` everywhere.
- macOS: the `bindgen` layout tests in `src/coreaudio/coreaudio.rs` were
  removed (they dereference null pointers, which current Rust rejects), and
  `extern` blocks are `unsafe extern`.
- Windows: device setup returns `None` instead of asserting.
