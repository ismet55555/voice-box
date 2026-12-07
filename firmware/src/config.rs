//! Tunable constants
//!
//! Everything you might want to tweak lives here, in one place.

/// Audio sample rate, which MUST match the Audacity export (Project Rate)
pub const SAMPLE_RATE_HZ: u32 = 16_000;

/// Silence appended after each clip (100 ms). Lets the DMA flush the
/// last real samples and avoids a click when the amp turns off.
pub const SILENCE_TAIL_FRAMES: usize = (SAMPLE_RATE_HZ / 10) as usize;

/// Time for the MAX98357A to wake up after SD goes high, before audio starts
pub const AMP_WARMUP_MS: u64 = 10;

/// After the button is released, wait this long for contact bounce to settle
/// before going to sleep. Otherwise a bounce could wake the chip straight away.
pub const BUTTON_RELEASE_DEBOUNCE_MS: u64 = 50;

/// Upper bound on waiting for the DMA to finish the final chunk
pub const DRAIN_TIMEOUT_MS: u64 = 500;

/// DMA stream buffer size in bytes. 4092 × 4 ≈ 16 KB ≈ 256 ms of stereo
/// 16 kHz audio, which is plenty of headroom so playback never stutters.
pub const DMA_BUFFER_BYTES: usize = 4092 * 4;

/// Size of each DMA descriptor chunk (≈ 32 ms of audio)
pub const DMA_CHUNK_BYTES: usize = 2048;

/// Max combined size of both clips. The app partition is 0x3F0000
/// (≈ 4.13 MB) on the 4 MB C3. This leaves ~200 KB for the code itself.
pub const MAX_AUDIO_BYTES: usize = 3_900_000;
