use crate::mixer::MixerControl;

/// No sound backend on this system: always silent.
pub fn start() -> Option<MixerControl> {
    None
}
