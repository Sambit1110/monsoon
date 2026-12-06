#![allow(non_upper_case_globals)]

use crate::mixer::{Mixer, MixerControl};

#[allow(warnings)]
#[path = "coreaudio/coreaudio.rs"]
mod coreaudio;

// bindgen lost some defines from coreaudio.rs
const _saudio_kAudioFormatLinearPCM: u32 = 1819304813; //'lpcm';
const _saudio_kLinearPCMFormatFlagIsFloat: u32 = 1 << 0;
const _saudio_kAudioFormatFlagIsPacked: u32 = 1 << 3;

use coreaudio::*;

mod consts {
    pub const RATE: u32 = 44100;
    pub const CHANNELS: u32 = 2;
    pub const BUFFER_FRAMES: u32 = 4096;
}

unsafe extern "C" fn saudio_coreaudio_callback(
    user_data: *mut ::std::os::raw::c_void,
    queue: _saudio_AudioQueueRef,
    buffer: _saudio_AudioQueueBufferRef,
) {
    unsafe {
        let mixer = &mut *(user_data as *mut Mixer);

        let num_frames = (*buffer).mAudioDataByteSize / (2 * 4);
        let buf =
            std::slice::from_raw_parts_mut((*buffer).mAudioData as *mut f32, num_frames as usize * 2);

        mixer.fill_audio_buffer(buf, num_frames as _);

        AudioQueueEnqueueBuffer(queue, buffer, 0, std::ptr::null_mut());
    }
}

/// Starts the output queue. `None` (silence) when CoreAudio will not give us one.
pub fn start() -> Option<MixerControl> {
    let (mixer_builder, mixer_ctrl) = Mixer::new();
    let mixer = Box::into_raw(Box::new(mixer_builder.build()));

    unsafe {
        let fmt = _saudio_AudioStreamBasicDescription {
            mSampleRate: consts::RATE as f64,
            mFormatID: _saudio_kAudioFormatLinearPCM,
            mFormatFlags: _saudio_kLinearPCMFormatFlagIsFloat | _saudio_kAudioFormatFlagIsPacked,
            mFramesPerPacket: 1,
            mChannelsPerFrame: consts::CHANNELS,
            mBytesPerFrame: 4 * consts::CHANNELS,
            mBytesPerPacket: 4 * consts::CHANNELS,
            mBitsPerChannel: 32,
            mReserved: 0,
        };
        let mut ca_audio_queue: _saudio_AudioQueueRef = std::mem::zeroed();
        let res = AudioQueueNewOutput(
            &fmt,
            Some(saudio_coreaudio_callback),
            mixer as *mut _,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            0,
            &mut ca_audio_queue,
        );
        if res != 0 || ca_audio_queue.is_null() {
            // The queue never started, so nothing else holds the mixer.
            drop(Box::from_raw(mixer));
            return None;
        }

        // From here on the queue may call back into the mixer, so on any
        // failure it is disposed of first and only then is the mixer freed.
        let give_up = |queue: _saudio_AudioQueueRef| {
            AudioQueueDispose(queue, true);
            drop(Box::from_raw(mixer));
            None
        };

        // create 2 audio buffers
        for _ in 0..2 {
            let mut buf: _saudio_AudioQueueBufferRef = std::ptr::null_mut();
            let buf_byte_size = consts::BUFFER_FRAMES * fmt.mBytesPerFrame;
            let res = AudioQueueAllocateBuffer(ca_audio_queue, buf_byte_size, &mut buf);
            if res != 0 || buf.is_null() {
                return give_up(ca_audio_queue);
            }
            (*buf).mAudioDataByteSize = buf_byte_size;
            std::ptr::write_bytes(
                (*buf).mAudioData as *mut u8,
                0,
                (*buf).mAudioDataByteSize as usize,
            );
            AudioQueueEnqueueBuffer(ca_audio_queue, buf, 0, std::ptr::null_mut());
        }

        if AudioQueueStart(ca_audio_queue, std::ptr::null_mut()) != 0 {
            return give_up(ca_audio_queue);
        }
    }

    Some(mixer_ctrl)
}
