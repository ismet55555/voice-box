//! Audio playback: streams a mono clip from flash to the MAX98357A over I2S
//!
//! Data path:
//!   flash (mono i16) → MonoToStereo (CPU copy) → DMA stream buffer (RAM) → I2S → amp
//!
//! Why copy at all? The ESP32's DMA can't read from flash, so samples
//! have to pass through a RAM buffer. Converting mono → stereo during that
//! copy means the clips only take half the flash.

use defmt::{info, warn};
use embassy_time::{Duration, with_timeout};
use esp_hal::{Async, dma::DmaTxStreamBuf, i2s::master::I2sTx};

use crate::config::{DRAIN_TIMEOUT_MS, SAMPLE_RATE_HZ, SILENCE_TAIL_FRAMES};

//////////////////////////////////////////////////////////////////////////////
//                           MONO → STEREO SOURCE
//////////////////////////////////////////////////////////////////////////////

/// Reads 16-bit mono samples from a clip and writes them out as stereo
/// I2S frames (the same sample on left and right), followed by a short
/// silence tail.
///
/// One stereo frame = 4 bytes: `[L lo, L hi, R lo, R hi]`
struct MonoToStereo<'a> {
    /// Raw clip bytes (s16le)
    clip: &'a [u8],
    /// Byte position of the next sample in `clip`
    position: usize,
    /// How many silent frames are still to be emitted after the clip ends
    silence_frames_left: usize,
}

impl<'a> MonoToStereo<'a> {
    fn new(clip: &'a [u8]) -> Self {
        Self {
            clip,
            position: 0,
            silence_frames_left: SILENCE_TAIL_FRAMES,
        }
    }

    /// `true` once the whole clip AND the silence tail have been emitted
    fn is_finished(&self) -> bool {
        self.position + 2 > self.clip.len() && self.silence_frames_left == 0
    }

    /// Fills `out` with as many whole stereo frames as fit.
    /// Returns the number of bytes written (always a multiple of 4).
    fn fill(&mut self, out: &mut [u8]) -> usize {
        let mut written = 0;

        while written + 4 <= out.len() {
            // Next mono sample: from the clip first, then silence, then stop
            let sample: [u8; 2] = if self.position + 2 <= self.clip.len() {
                let s = [self.clip[self.position], self.clip[self.position + 1]];
                self.position += 2;
                s
            } else if self.silence_frames_left > 0 {
                self.silence_frames_left -= 1;
                [0, 0]
            } else {
                break;
            };

            // The same sample on both channels. The MAX98357A then sounds right
            // whichever channel mode its SD pin voltage selects (L, R or (L+R)/2).
            out[written..written + 2].copy_from_slice(&sample); // Left
            out[written + 2..written + 4].copy_from_slice(&sample); // Right
            written += 4;
        }

        written
    }
}

//////////////////////////////////////////////////////////////////////////////
//                               PLAYBACK
//////////////////////////////////////////////////////////////////////////////

/// Plays `clip` start to finish, then returns.
///
/// * `i2s_tx` - Configured I2S transmitter (consumed; we only play once per boot)
/// * `buffer` - DMA stream buffer from `dma_tx_stream_buffer!`
/// * `clip`   - Raw 16 kHz mono s16le audio
pub async fn play_clip(i2s_tx: I2sTx<'_, Async>, mut buffer: DmaTxStreamBuf, clip: &[u8]) {
    let seconds = clip.len() as f32 / 2.0 / SAMPLE_RATE_HZ as f32;
    info!("Playing clip: {} bytes (~{} s)", clip.len(), seconds);

    let mut source = MonoToStereo::new(clip);

    // 1) Pre-fill the buffer BEFORE starting the transfer, so the DMA has
    //    data queued from the very first I2S clock edge.
    buffer.push_with(|chunk| source.fill(chunk));

    // 2) Start streaming. Once started, the DMA walks the descriptor list on its own.
    let Ok(mut transfer) = i2s_tx.write(buffer) else {
        warn!("Could not start the I2S transfer");
        return;
    };

    // 3) Keep topping up the buffer as the DMA frees space.
    //    `wait_for_available_async` wakes each time a chunk has been sent.
    //    It errors if the buffer ran completely dry (an underrun).
    while !source.is_finished() {
        if transfer.wait_for_available_async().await.is_err() {
            warn!("Audio buffer ran dry (underrun); stopping early");
            break;
        }
        transfer.push_with(|chunk| source.fill(chunk));
    }

    // 4) Let the DMA play out what's still queued. When it runs out of
    //    filled descriptors it stops on its own (it does NOT loop old data).
    let drain = transfer.wait_for_done_async();
    if with_timeout(Duration::from_millis(DRAIN_TIMEOUT_MS), drain)
        .await
        .is_err()
    {
        warn!("Timed out waiting for the DMA to drain");
    }

    // 5) Stop the I2S peripheral and release everything
    let _ = transfer.stop();
    info!("Clip finished");
}
