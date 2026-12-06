#![allow(non_camel_case_types)]

//! The ALSA functions we use, found at run time with dlopen so the
//! program starts on machines that have no sound library at all.

use std::ffi::CString;
use std::os::raw::{c_char, c_int, c_long, c_uint, c_ulong, c_void};

#[repr(C)]
pub struct snd_pcm_t {
    _private: [u8; 0],
}
#[repr(C)]
pub struct snd_pcm_hw_params_t {
    _private: [u8; 0],
}
#[repr(C)]
pub struct snd_pcm_sw_params_t {
    _private: [u8; 0],
}

pub type snd_pcm_uframes_t = c_ulong;
pub type snd_pcm_sframes_t = c_long;

pub const SND_PCM_STREAM_PLAYBACK: c_int = 0;
pub const SND_PCM_ACCESS_RW_INTERLEAVED: c_int = 3;
pub const SND_PCM_FORMAT_FLOAT_LE: c_int = 14;

macro_rules! alsa_functions {
    (
        $($name:ident($($arg:ty),*) $(-> $ret:ty)?;)*
        @optional
        $($oname:ident($($oarg:ty),*) $(-> $oret:ty)?;)*
    ) => {
        /// A loaded ALSA library. The library is never unloaded.
        pub struct Alsa {
            $(pub $name: unsafe extern "C" fn($($arg),*) $(-> $ret)?,)*
            $(pub $oname: Option<unsafe extern "C" fn($($oarg),*) $(-> $oret)?>,)*
        }

        impl Alsa {
            /// Loads `library` and finds every function. `None` if the
            /// library or any one of the functions is missing.
            pub fn load(library: &str) -> Option<Alsa> {
                let library = CString::new(library).ok()?;
                // SAFETY: dlopen and dlsym are given valid C strings; each
                // symbol is the function ALSA documents under that name, with
                // the signature declared above.
                unsafe {
                    let handle = libc::dlopen(library.as_ptr(), libc::RTLD_NOW | libc::RTLD_LOCAL);
                    if handle.is_null() {
                        return None;
                    }
                    Some(Alsa {
                        $($name: {
                            let symbol = libc::dlsym(
                                handle,
                                concat!(stringify!($name), "\0").as_ptr() as *const c_char,
                            );
                            if symbol.is_null() {
                                libc::dlclose(handle);
                                return None;
                            }
                            std::mem::transmute::<
                                *mut c_void,
                                unsafe extern "C" fn($($arg),*) $(-> $ret)?,
                            >(symbol)
                        },)*
                        // A missing optional function is not an error.
                        $($oname: {
                            let symbol = libc::dlsym(
                                handle,
                                concat!(stringify!($oname), "\0").as_ptr() as *const c_char,
                            );
                            if symbol.is_null() {
                                None
                            } else {
                                Some(std::mem::transmute::<
                                    *mut c_void,
                                    unsafe extern "C" fn($($oarg),*) $(-> $oret)?,
                                >(symbol))
                            }
                        },)*
                    })
                }
            }
        }
    };
}

alsa_functions! {
    snd_pcm_open(*mut *mut snd_pcm_t, *const c_char, c_int, c_int) -> c_int;
    snd_pcm_close(*mut snd_pcm_t) -> c_int;
    snd_pcm_hw_params_malloc(*mut *mut snd_pcm_hw_params_t) -> c_int;
    snd_pcm_hw_params_any(*mut snd_pcm_t, *mut snd_pcm_hw_params_t) -> c_int;
    snd_pcm_hw_params_set_access(*mut snd_pcm_t, *mut snd_pcm_hw_params_t, c_int) -> c_int;
    snd_pcm_hw_params_set_format(*mut snd_pcm_t, *mut snd_pcm_hw_params_t, c_int) -> c_int;
    snd_pcm_hw_params_set_buffer_size(*mut snd_pcm_t, *mut snd_pcm_hw_params_t, snd_pcm_uframes_t) -> c_int;
    snd_pcm_hw_params_set_channels(*mut snd_pcm_t, *mut snd_pcm_hw_params_t, c_uint) -> c_int;
    snd_pcm_hw_params_set_rate_near(*mut snd_pcm_t, *mut snd_pcm_hw_params_t, *mut c_uint, *mut c_int) -> c_int;
    snd_pcm_hw_params(*mut snd_pcm_t, *mut snd_pcm_hw_params_t) -> c_int;
    snd_pcm_hw_params_free(*mut snd_pcm_hw_params_t);
    snd_pcm_sw_params_malloc(*mut *mut snd_pcm_sw_params_t) -> c_int;
    snd_pcm_sw_params_current(*mut snd_pcm_t, *mut snd_pcm_sw_params_t) -> c_int;
    snd_pcm_sw_params_set_start_threshold(*mut snd_pcm_t, *mut snd_pcm_sw_params_t, snd_pcm_uframes_t) -> c_int;
    snd_pcm_sw_params(*mut snd_pcm_t, *mut snd_pcm_sw_params_t) -> c_int;
    snd_pcm_sw_params_free(*mut snd_pcm_sw_params_t);
    snd_pcm_prepare(*mut snd_pcm_t) -> c_int;
    snd_pcm_wait(*mut snd_pcm_t, c_int) -> c_int;
    snd_pcm_writei(*mut snd_pcm_t, *const c_void, snd_pcm_uframes_t) -> snd_pcm_sframes_t;
    snd_pcm_recover(*mut snd_pcm_t, c_int, c_int) -> c_int;
    @optional
    snd_lib_error_set_handler(snd_lib_error_handler_t) -> c_int;
}

/// `void handler(const char *file, int line, const char *function, int err,
/// const char *fmt, ...)`. The `...` cannot be written in a Rust definition.
pub type snd_lib_error_handler_t =
    Option<unsafe extern "C" fn(*const c_char, c_int, *const c_char, c_int, *const c_char)>;

/// Does nothing, so libasound prints nothing to the student's terminal when
/// there is no sound card. Declared without the `...`: the C caller passes the
/// extra arguments in registers or on the stack, and a callee that never reads
/// them is safe on the x86_64 and aarch64 Linux calling conventions.
pub unsafe extern "C" fn quiet_error_handler(
    _file: *const c_char,
    _line: c_int,
    _function: *const c_char,
    _err: c_int,
    _fmt: *const c_char,
) {
}
