use crate::PlaySoundParams;

use std::cell::Cell;
use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::mpsc;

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

        self.sample += n;

        match data.get(..n) {
            Some(data) => data,
            None => data,
        }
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

                for (b, s) in buffer.iter_mut().zip(samples) {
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
                self.mixer_state.swap_remove(i);
            } else {
                i += 1;
            }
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
    if (channels_count != 1 && channels_count != 2) || sample_rate == 0 {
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
