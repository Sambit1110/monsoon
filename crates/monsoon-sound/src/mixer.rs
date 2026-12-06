use crate::PlaySoundParams;

use std::cell::Cell;
use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::mpsc;

/// The most one-shot copies of the same sound that play at once.
const MAX_COPIES: usize = 4;

enum AudioMessage {
    AddSound(u32, Vec<f32>),
    Play(u32, bool, f32),
    StopAll(u32),
}

struct SoundState {
    sound_id: u32,
    sample: usize,
    data: Arc<[f32]>,
    looped: bool,
    volume: f32,
}

impl SoundState {
    fn get_samples(&mut self, n: usize) -> &[f32] {
        let data = self.data.get(self.sample..).unwrap_or(&[]);
        let data = data.get(..n).unwrap_or(data);

        self.sample += data.len();

        data
    }

    fn rewind(&mut self) {
        self.sample = 0;
    }
}

pub struct Mixer {
    rx: mpsc::Receiver<AudioMessage>,
    sounds: HashMap<u32, Arc<[f32]>>,
    mixer_state: Vec<SoundState>,
}

pub struct MixerBuilder {
    rx: mpsc::Receiver<AudioMessage>,
}

pub struct MixerControl {
    tx: mpsc::Sender<AudioMessage>,
    sound_id: Cell<u32>,
}

impl MixerControl {
    /// Decodes the bytes and hands them to the mixer. `None` when the bytes
    /// are not a sound we can read.
    pub fn load(&self, data: &[u8]) -> Option<u32> {
        let samples = catch_unwind(AssertUnwindSafe(|| load_samples_from_file(data)))
            .ok()?
            .ok()?;

        let sound_id = self.sound_id.get();
        self.tx.send(AudioMessage::AddSound(sound_id, samples)).ok()?;
        self.sound_id.set(sound_id + 1);

        Some(sound_id)
    }

    pub fn play(&self, sound_id: u32, params: PlaySoundParams) {
        self.send(AudioMessage::Play(sound_id, params.looped, params.volume));
    }

    pub fn stop_all(&self, sound_id: u32) {
        self.send(AudioMessage::StopAll(sound_id));
    }

    fn send(&self, message: AudioMessage) {
        // If the audio thread has gone, there is nobody left to hear it.
        let _ = self.tx.send(message);
    }
}

impl MixerBuilder {
    pub fn build(self) -> Mixer {
        Mixer {
            rx: self.rx,
            sounds: HashMap::new(),
            mixer_state: vec![],
        }
    }
}

impl Mixer {
    pub fn new() -> (MixerBuilder, MixerControl) {
        let (tx, rx) = mpsc::channel();

        (
            MixerBuilder { rx },
            MixerControl {
                tx,
                sound_id: Cell::new(0),
            },
        )
    }

    pub fn fill_audio_buffer(&mut self, buffer: &mut [f32], _frames: usize) {
        while let Ok(message) = self.rx.try_recv() {
            match message {
                AudioMessage::AddSound(id, data) => {
                    self.sounds.insert(id, data.into());
                }
                AudioMessage::Play(sound_id, looped, volume) => {
                    if let Some(data) = self.sounds.get(&sound_id) {
                        // The same sound can overlap itself only a few times; the
                        // oldest copy (the list is kept oldest first) makes room.
                        if !looped {
                            let same = |s: &SoundState| s.sound_id == sound_id && !s.looped;
                            if self.mixer_state.iter().filter(|s| same(s)).count() >= MAX_COPIES {
                                if let Some(oldest) = self.mixer_state.iter().position(same) {
                                    self.mixer_state.remove(oldest);
                                }
                            }
                        }
                        self.mixer_state.push(SoundState {
                            sound_id,
                            sample: 0,
                            data: data.clone(),
                            looped,
                            volume,
                        });
                    }
                }
                AudioMessage::StopAll(sound_id) => {
                    self.mixer_state.retain(|s| s.sound_id != sound_id);
                }
            }
        }

        // zeroize the buffer
        buffer.fill(0.0);

        // Note: Doing manual iteration so we can remove sounds that finished playing
        let mut i = 0;

        while let Some(sound) = self.mixer_state.get_mut(i) {
            let volume = sound.volume;
            let mut remainder = buffer.len();

            loop {
                let samples = sound.get_samples(remainder);

                // Each pass through the loop continues where the last one ended.
                let filled = buffer.len() - remainder;
                for (b, s) in buffer[filled..].iter_mut().zip(samples) {
                    *b += s * volume;
                }

                remainder -= samples.len();

                // An empty looped sound would spin here forever.
                if remainder > 0 && sound.looped && !sound.data.is_empty() {
                    sound.rewind();
                    continue;
                }

                break;
            }

            if remainder > 0 {
                self.mixer_state.remove(i);
            } else {
                i += 1;
            }
        }

        // Many loud sounds together must not distort past full scale.
        for b in buffer.iter_mut() {
            *b = b.clamp(-1.0, 1.0);
        }
    }
}

/// Parse ogg/wav and get it resampled to 44100, 2 channel data. Anything we
/// cannot read is an `Err`, never a panic.
pub fn load_samples_from_file(bytes: &[u8]) -> Result<Vec<f32>, ()> {
    let mut audio_stream = {
        let file = std::io::Cursor::new(bytes);
        audrey::Reader::new(file).map_err(|_| ())?
    };

    let description = audio_stream.description();
    let channels_count = description.channel_count();
    let sample_rate = description.sample_rate();
    if (channels_count != 1 && channels_count != 2) || !(4000..=384_000).contains(&sample_rate) {
        return Err(());
    }

    let mut frames: Vec<f32> = Vec::with_capacity(4096);
    for sample in audio_stream.samples::<f32>() {
        let sample = sample.map_err(|_| ())?;
        if channels_count == 1 {
            frames.push(sample);
            frames.push(sample);
        } else {
            frames.push(sample);
        }
    }

    // A stereo file cut in the middle of a frame.
    if frames.len() % 2 == 1 {
        frames.pop();
    }

    // stupid nearest-neighbor resampler
    if sample_rate != 44100 && !frames.is_empty() {
        let mut new_length = ((44100 as f32 / sample_rate as f32) * frames.len() as f32) as usize;

        // `new_length` must be an even number
        new_length -= new_length % 2;

        let mut resampled = vec![0.0; new_length];

        for (n, sample) in resampled.chunks_exact_mut(2).enumerate() {
            let ix = 2 * ((n as f32 / new_length as f32) * frames.len() as f32) as usize;
            sample[0] = frames.get(ix).copied().unwrap_or(0.0);
            sample[1] = frames.get(ix + 1).copied().unwrap_or(0.0);
        }
        return Ok(resampled);
    }

    Ok(frames)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 16-bit PCM WAV file made from `samples`.
    fn wav(channels: u16, rate: u32, samples: &[i16]) -> Vec<u8> {
        let data_len = (samples.len() * 2) as u32;
        let mut b = Vec::new();
        b.extend_from_slice(b"RIFF");
        b.extend_from_slice(&(36 + data_len).to_le_bytes());
        b.extend_from_slice(b"WAVEfmt ");
        b.extend_from_slice(&16u32.to_le_bytes());
        b.extend_from_slice(&1u16.to_le_bytes());
        b.extend_from_slice(&channels.to_le_bytes());
        b.extend_from_slice(&rate.to_le_bytes());
        b.extend_from_slice(&(rate * channels as u32 * 2).to_le_bytes());
        b.extend_from_slice(&(channels * 2).to_le_bytes());
        b.extend_from_slice(&16u16.to_le_bytes());
        b.extend_from_slice(b"data");
        b.extend_from_slice(&data_len.to_le_bytes());
        for s in samples {
            b.extend_from_slice(&s.to_le_bytes());
        }
        b
    }

    fn close(a: &[f32], b: &[f32]) -> bool {
        a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() < 0.001)
    }

    #[test]
    fn garbage_and_empty_bytes_are_an_error() {
        assert!(load_samples_from_file(b"not a sound at all").is_err());
        assert!(load_samples_from_file(&[]).is_err());
    }

    #[test]
    fn a_truncated_wav_is_an_error() {
        let bytes = wav(1, 44100, &[1000, 2000, 3000, 4000]);
        assert!(load_samples_from_file(&bytes[..20]).is_err());
        // Header intact but the sample data cut short.
        assert!(load_samples_from_file(&bytes[..bytes.len() - 3]).is_err());
    }

    #[test]
    fn a_zero_rate_or_three_channel_wav_is_an_error() {
        assert!(load_samples_from_file(&wav(1, 0, &[1, 2, 3, 4])).is_err());
        assert!(load_samples_from_file(&wav(3, 44100, &[1, 2, 3, 4, 5, 6])).is_err());
    }

    #[test]
    fn mono_is_doubled_to_stereo() {
        let frames = load_samples_from_file(&wav(1, 44100, &[16384, -16384])).unwrap();
        assert!(close(&frames, &[0.5, 0.5, -0.5, -0.5]), "{frames:?}");
    }

    #[test]
    fn stereo_is_kept_as_it_is() {
        let frames = load_samples_from_file(&wav(2, 44100, &[16384, -16384, 8192, 0])).unwrap();
        assert!(close(&frames, &[0.5, -0.5, 0.25, 0.0]), "{frames:?}");
    }

    #[test]
    fn a_half_rate_wav_is_resampled_to_twice_as_long() {
        let frames = load_samples_from_file(&wav(1, 22050, &[16384, -16384])).unwrap();
        assert_eq!(frames.len(), 8);
        assert_eq!(frames.len() % 2, 0);
        assert!(close(&frames[..4], &[0.5, 0.5, 0.5, 0.5]), "{frames:?}");
        assert!(close(&frames[4..], &[-0.5, -0.5, -0.5, -0.5]), "{frames:?}");
    }

    #[test]
    fn an_odd_stereo_sample_count_never_panics_and_stays_even() {
        for rate in [44100, 22050, 8000, 48000] {
            if let Ok(frames) = load_samples_from_file(&wav(2, rate, &[100, 200, 300])) {
                assert_eq!(frames.len() % 2, 0, "rate {rate}");
            }
        }
    }

    #[test]
    fn an_empty_wav_loads_as_nothing() {
        for rate in [44100, 22050] {
            if let Ok(frames) = load_samples_from_file(&wav(1, rate, &[])) {
                assert!(frames.is_empty());
            }
        }
    }

    fn mixer_with(id: u32, data: Vec<f32>) -> (Mixer, MixerControl) {
        let (builder, ctrl) = Mixer::new();
        ctrl.tx.send(AudioMessage::AddSound(id, data)).unwrap();
        (builder.build(), ctrl)
    }

    fn params(looped: bool, volume: f32) -> PlaySoundParams {
        PlaySoundParams { looped, volume }
    }

    #[test]
    fn a_sound_plays_once_at_its_volume_then_ends() {
        let (mut mixer, ctrl) = mixer_with(0, vec![1.0, 1.0, 0.5, 0.5]);
        ctrl.play(0, params(false, 0.5));
        let mut buf = [9.0; 6];
        mixer.fill_audio_buffer(&mut buf, 3);
        assert_eq!(buf, [0.5, 0.5, 0.25, 0.25, 0.0, 0.0]);
        assert!(mixer.mixer_state.is_empty());
        mixer.fill_audio_buffer(&mut buf, 3);
        assert_eq!(buf, [0.0; 6]);
    }

    #[test]
    fn a_looped_sound_repeats_until_stopped() {
        let (mut mixer, ctrl) = mixer_with(0, vec![0.25, 0.5]);
        ctrl.play(0, params(true, 1.0));
        let mut buf = [0.0; 5];
        mixer.fill_audio_buffer(&mut buf, 2);
        assert_eq!(buf, [0.25, 0.5, 0.25, 0.5, 0.25]);
        assert_eq!(mixer.mixer_state.len(), 1);
        ctrl.stop_all(0);
        mixer.fill_audio_buffer(&mut buf, 2);
        assert_eq!(buf, [0.0; 5]);
        assert!(mixer.mixer_state.is_empty());
    }

    #[test]
    fn stopping_one_sound_leaves_the_others() {
        let (mut mixer, ctrl) = mixer_with(0, vec![1.0, 1.0]);
        ctrl.tx.send(AudioMessage::AddSound(1, vec![0.5, 0.5])).unwrap();
        ctrl.play(0, params(true, 1.0));
        ctrl.play(1, params(true, 1.0));
        ctrl.stop_all(0);
        let mut buf = [0.0; 2];
        mixer.fill_audio_buffer(&mut buf, 1);
        assert_eq!(buf, [0.5, 0.5]);
    }

    #[test]
    fn playing_an_unknown_sound_does_nothing() {
        let (mut mixer, ctrl) = mixer_with(0, vec![1.0, 1.0]);
        ctrl.play(7, params(false, 1.0));
        let mut buf = [0.0; 2];
        mixer.fill_audio_buffer(&mut buf, 1);
        assert_eq!(buf, [0.0; 2]);
    }

    #[test]
    fn an_empty_looped_sound_does_not_hang() {
        let (mut mixer, ctrl) = mixer_with(0, vec![]);
        ctrl.play(0, params(true, 1.0));
        let mut buf = [1.0; 4];
        mixer.fill_audio_buffer(&mut buf, 2);
        assert_eq!(buf, [0.0; 4]);
        assert!(mixer.mixer_state.is_empty());
    }

    #[test]
    fn load_hands_a_decoded_sound_to_the_mixer() {
        let (builder, ctrl) = Mixer::new();
        let mut mixer = builder.build();
        assert_eq!(ctrl.load(b"garbage"), None);
        let id = ctrl.load(&wav(1, 44100, &[16384])).unwrap();
        ctrl.play(id, params(false, 1.0));
        let mut buf = [0.0; 2];
        mixer.fill_audio_buffer(&mut buf, 1);
        assert!(close(&buf, &[0.5, 0.5]), "{buf:?}");
    }

    #[test]
    fn the_same_sound_never_piles_up_beyond_four_copies() {
        let (mut mixer, ctrl) = mixer_with(0, vec![1.0; 2000]);
        for _ in 0..10 {
            ctrl.play(0, params(false, 1.0));
        }
        let mut buf = [0.0; 2];
        mixer.fill_audio_buffer(&mut buf, 1);
        assert!(mixer.mixer_state.len() <= 4, "{}", mixer.mixer_state.len());
    }

    #[test]
    fn a_looped_sound_survives_a_pile_of_plays_of_the_same_id() {
        let (mut mixer, ctrl) = mixer_with(0, vec![0.01; 2000]);
        ctrl.play(0, params(true, 1.0));
        for _ in 0..10 {
            ctrl.play(0, params(false, 1.0));
        }
        let mut buf = [0.0; 2];
        mixer.fill_audio_buffer(&mut buf, 1);
        assert!(mixer.mixer_state.iter().any(|s| s.looped));
        assert_eq!(mixer.mixer_state.iter().filter(|s| !s.looped).count(), 4);
    }

    #[test]
    fn the_mix_never_leaves_minus_one_to_one() {
        let (mut mixer, ctrl) = mixer_with(0, vec![0.9, -0.9]);
        ctrl.tx.send(AudioMessage::AddSound(1, vec![0.9, -0.9])).unwrap();
        for id in [0, 1] {
            for _ in 0..4 {
                ctrl.play(id, params(false, 1.0));
            }
        }
        let mut buf = [0.0; 2];
        mixer.fill_audio_buffer(&mut buf, 1);
        assert!(buf.iter().all(|s| (-1.0..=1.0).contains(s)), "{buf:?}");
        assert_eq!(buf, [1.0, -1.0]);
    }

    #[test]
    fn a_one_hertz_wav_is_refused() {
        assert!(load_samples_from_file(&wav(1, 1, &[1, 2, 3, 4])).is_err());
        assert!(load_samples_from_file(&wav(1, 1_000_000, &[1, 2, 3, 4])).is_err());
        assert!(load_samples_from_file(&wav(1, 8000, &[1, 2, 3, 4])).is_ok());
    }
}
