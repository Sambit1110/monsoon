//! Loading and playing sounds.
//!
//! Vendored from quad-snd 0.2.8 (see NOTICE.md). Nothing in here panics and
//! nothing prints: a missing sound library, a missing output device or a sound
//! file that cannot be read all mean silence.

mod error;

pub use error::Error;

#[cfg(target_os = "linux")]
#[path = "alsa_snd.rs"]
mod snd;

#[cfg(target_os = "linux")]
mod alsa_lib;

#[cfg(target_os = "macos")]
#[path = "coreaudio_snd.rs"]
mod snd;

#[cfg(target_os = "windows")]
#[path = "wasapi_snd.rs"]
mod snd;

#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
#[path = "dummy_snd.rs"]
mod snd;

mod mixer;

use mixer::MixerControl;

pub struct PlaySoundParams {
    pub looped: bool,
    pub volume: f32,
}

/// The connection to the speakers. When there is no way to make sound it is
/// silent, and everything done with it does nothing.
pub struct AudioContext {
    mixer_ctrl: Option<MixerControl>,
}

impl AudioContext {
    pub fn new() -> AudioContext {
        AudioContext {
            mixer_ctrl: snd::start(),
        }
    }

    /// Like `new`, but loads the named ALSA library file instead of
    /// `libasound.so.2`.
    #[cfg(target_os = "linux")]
    pub fn with_library(name: &str) -> AudioContext {
        AudioContext {
            mixer_ctrl: snd::start_with_library(name),
        }
    }

    pub fn is_silent(&self) -> bool {
        self.mixer_ctrl.is_none()
    }
}

pub struct Sound {
    sound_id: Option<u32>,
}

impl Sound {
    /// Decodes WAV or OGG bytes. Bytes that cannot be decoded give a sound
    /// that plays nothing.
    pub fn load(ctx: &AudioContext, data: &[u8]) -> Sound {
        let sound_id = ctx.mixer_ctrl.as_ref().and_then(|mixer| mixer.load(data));
        Sound { sound_id }
    }

    pub fn play(&self, ctx: &AudioContext, params: PlaySoundParams) {
        if let (Some(mixer), Some(id)) = (&ctx.mixer_ctrl, self.sound_id) {
            mixer.play(id, params);
        }
    }

    pub fn stop(&self, ctx: &AudioContext) {
        if let (Some(mixer), Some(id)) = (&ctx.mixer_ctrl, self.sound_id) {
            mixer.stop_all(id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "linux")]
    #[test]
    fn a_missing_sound_library_means_silence() {
        let ctx = AudioContext::with_library("libmonsoon-no-such-library.so.9");
        assert!(ctx.is_silent());
        let sound = Sound::load(&ctx, &[]);
        sound.play(
            &ctx,
            PlaySoundParams {
                looped: true,
                volume: 1.0,
            },
        );
        sound.stop(&ctx);
    }

    #[test]
    fn broken_bytes_give_a_silent_sound() {
        // The decoder itself, whatever the machine's speakers are doing.
        assert!(mixer::load_samples_from_file(b"not a sound at all").is_err());

        let ctx = AudioContext::new();
        let sound = Sound::load(&ctx, b"not a sound at all");
        sound.play(
            &ctx,
            PlaySoundParams {
                looped: false,
                volume: 1.0,
            },
        );
    }
}
