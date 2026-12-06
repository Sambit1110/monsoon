// roughly based on http://equalarea.com/paul/alsa-audio.html

use crate::alsa_lib::*;
use crate::mixer::{Mixer, MixerControl};

use std::sync::mpsc;

mod consts {
    pub const LIBRARY: &str = "libasound.so.2";
    pub const DEVICES: &[&str] = &["default\0", "pipewire\0"];
    pub const RATE: u32 = 44100;
    pub const CHANNELS: u32 = 2;
    pub const PCM_BUFFER_SIZE: ::std::os::raw::c_ulong = 4096;
}

/// Opens and sets up the output device. `None` when there is no device or it
/// will not take our settings.
unsafe fn setup_pcm_device(alsa: &Alsa) -> Option<*mut snd_pcm_t> {
    unsafe {
        let mut pcm_handle = std::ptr::null_mut();

        // Open the PCM device in playback mode
        if !consts::DEVICES.iter().any(|device| {
            (alsa.snd_pcm_open)(
                &mut pcm_handle,
                device.as_ptr() as _,
                SND_PCM_STREAM_PLAYBACK,
                0,
            ) >= 0
        }) {
            return None;
        }

        if configure(alsa, pcm_handle).is_none() {
            (alsa.snd_pcm_close)(pcm_handle);
            return None;
        }

        Some(pcm_handle)
    }
}

unsafe fn configure(alsa: &Alsa, pcm_handle: *mut snd_pcm_t) -> Option<()> {
    unsafe {
        let mut hw_params: *mut snd_pcm_hw_params_t = std::ptr::null_mut();
        if (alsa.snd_pcm_hw_params_malloc)(&mut hw_params) < 0 || hw_params.is_null() {
            return None;
        }
        let mut rate = consts::RATE;
        let hw_ok = (alsa.snd_pcm_hw_params_any)(pcm_handle, hw_params) >= 0
            && (alsa.snd_pcm_hw_params_set_access)(
                pcm_handle,
                hw_params,
                SND_PCM_ACCESS_RW_INTERLEAVED,
            ) >= 0
            && (alsa.snd_pcm_hw_params_set_format)(pcm_handle, hw_params, SND_PCM_FORMAT_FLOAT_LE)
                >= 0
            && (alsa.snd_pcm_hw_params_set_buffer_size)(
                pcm_handle,
                hw_params,
                consts::PCM_BUFFER_SIZE,
            ) >= 0
            && (alsa.snd_pcm_hw_params_set_channels)(pcm_handle, hw_params, consts::CHANNELS) >= 0
            && (alsa.snd_pcm_hw_params_set_rate_near)(
                pcm_handle,
                hw_params,
                &mut rate,
                std::ptr::null_mut(),
            ) >= 0
            && (alsa.snd_pcm_hw_params)(pcm_handle, hw_params) >= 0;
        (alsa.snd_pcm_hw_params_free)(hw_params);
        if !hw_ok {
            return None;
        }

        // Start playing as soon as there is data.
        let mut sw_params: *mut snd_pcm_sw_params_t = std::ptr::null_mut();
        if (alsa.snd_pcm_sw_params_malloc)(&mut sw_params) < 0 || sw_params.is_null() {
            return None;
        }
        let sw_ok = (alsa.snd_pcm_sw_params_current)(pcm_handle, sw_params) >= 0
            && (alsa.snd_pcm_sw_params_set_start_threshold)(pcm_handle, sw_params, 0) >= 0
            && (alsa.snd_pcm_sw_params)(pcm_handle, sw_params) >= 0;
        (alsa.snd_pcm_sw_params_free)(sw_params);
        if !sw_ok {
            return None;
        }

        if (alsa.snd_pcm_prepare)(pcm_handle) < 0 {
            return None;
        }

        Some(())
    }
}

/// Runs the mixer into the device until the device gives up.
unsafe fn play_forever(alsa: &Alsa, pcm_handle: *mut snd_pcm_t, mut mixer: Mixer) {
    unsafe {
        let mut buffer: Vec<f32> = vec![0.0; consts::PCM_BUFFER_SIZE as usize * 2];
        let frames_to_deliver = consts::PCM_BUFFER_SIZE as usize;

        loop {
            // Wait for PCM to be ready for next write (no timeout)
            let waited = (alsa.snd_pcm_wait)(pcm_handle, -1);
            if waited < 0 && (alsa.snd_pcm_recover)(pcm_handle, waited, 1) < 0 {
                return;
            }

            // ask mixer to fill the buffer
            mixer.fill_audio_buffer(&mut buffer, frames_to_deliver);

            // send filled buffer back to alsa
            let written =
                (alsa.snd_pcm_writei)(pcm_handle, buffer.as_ptr() as *const _, frames_to_deliver as _);
            if written < 0 && (alsa.snd_pcm_recover)(pcm_handle, written as _, 1) < 0 {
                return;
            }
        }
    }
}

fn audio_thread(library: String, builder: crate::mixer::MixerBuilder, ready: mpsc::Sender<bool>) {
    let opened = Alsa::load(&library).and_then(|alsa| {
        // Without this, libasound writes "ALSA lib ..." lines to stderr when
        // there is no sound card. Not every build of the library has it.
        if let Some(set_handler) = alsa.snd_lib_error_set_handler {
            // SAFETY: the handler matches the type ALSA documents, bar the `...`.
            unsafe { set_handler(Some(quiet_error_handler)) };
        }
        // SAFETY: the functions come from the library just loaded.
        unsafe { setup_pcm_device(&alsa) }.map(|pcm_handle| (alsa, pcm_handle))
    });
    let Some((alsa, pcm_handle)) = opened else {
        let _ = ready.send(false);
        return;
    };
    let _ = ready.send(true);
    // SAFETY: as above; the device was opened by `setup_pcm_device`.
    unsafe {
        play_forever(&alsa, pcm_handle, builder.build());
        (alsa.snd_pcm_close)(pcm_handle);
    }
}

pub fn start() -> Option<MixerControl> {
    start_with_library(consts::LIBRARY)
}

/// Starts the audio thread. `None` (silence) when the library, a function in
/// it, or the output device is missing.
pub fn start_with_library(library: &str) -> Option<MixerControl> {
    let (mixer_builder, mixer_ctrl) = Mixer::new();
    let (ready_tx, ready_rx) = mpsc::channel();
    let library = library.to_string();

    std::thread::Builder::new()
        .name("monsoon-sound".to_string())
        .spawn(move || audio_thread(library, mixer_builder, ready_tx))
        .ok()?;

    match ready_rx.recv() {
        Ok(true) => Some(mixer_ctrl),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    const CHILD: &str = "MONSOON_ALSA_QUIET_CHILD";

    /// Runs in the child process only: opens the audio device and does nothing else.
    #[test]
    fn alsa_quiet_child() {
        if std::env::var_os(CHILD).is_some() {
            let _ = crate::AudioContext::new();
        }
    }

    #[test]
    fn opening_the_device_prints_nothing_from_libasound() {
        let exe = std::env::current_exe().unwrap();
        let output = std::process::Command::new(exe)
            .args(["snd::tests::alsa_quiet_child", "--exact", "--nocapture", "--test-threads=1"])
            .env(CHILD, "1")
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{stderr}");
        assert!(!stderr.contains("ALSA lib"), "{stderr}");
    }
}
