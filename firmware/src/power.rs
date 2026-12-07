//! Power management. Phase 1: amplifier enable only.
//! Phase 2 adds button release + deep sleep (see 8 → Step 5).

use embassy_time::Timer;
use esp_hal::gpio::Output;

use crate::config::AMP_WARMUP_MS;

/// MAX98357A shutdown control on the amp's SD pin.
/// A 10 kΩ pull-down keeps the amp OFF whenever we're not driving the pin high.
pub struct Amplifier<'d> {
    enable: Output<'d>,
}

impl<'d> Amplifier<'d> {
    /// * `enable` - GPIO wired to the amp's SD pin (start it Low = off)
    pub fn new(enable: Output<'d>) -> Self {
        Self { enable }
    }

    /// Turn the amp on and give it a moment to wake up
    pub async fn on(&mut self) {
        self.enable.set_high();
        Timer::after_millis(AMP_WARMUP_MS).await;
    }

    /// Turn the amp off (≈ 0.6 µA in shutdown)
    pub fn off(&mut self) {
        self.enable.set_low();
    }
}
