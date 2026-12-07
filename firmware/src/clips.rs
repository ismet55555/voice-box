//! Audio clips, baked into the firmware at compile time
//! Format: raw (header-less), 16 kHz, mono, signed 16-bit little-endian.
//! Phase 1: boot clip only. Phase 2 adds MAIN.

use crate::config::MAX_AUDIO_BYTES;

const BOOT_BYTES: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/audio/boot.raw"));

/// Played on power-on: plugging in USB, reset, or right after flashing
pub static BOOT: &[u8] = BOOT_BYTES;

// Compile-time sanity checks: a bad export fails the BUILD, not the device
const _: () = assert!(
    BOOT_BYTES.len() % 2 == 0,
    "boot.raw has an odd byte count; was it exported as 16-bit PCM?"
);
const _: () = assert!(BOOT_BYTES.len() <= MAX_AUDIO_BYTES, "boot.raw is too big");
