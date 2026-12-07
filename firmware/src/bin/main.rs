//! Voice Button, Phase 1: play the boot sound once on startup, then idle.
//!
//! Pin map (XIAO ESP32-C3):
//!   D3  / GPIO5  → amp SD (enable, 10k pull-down)
//!   D4  / GPIO6  → amp BCLK
//!   D5  / GPIO7  → amp LRC
//!   D10 / GPIO10 → amp DIN

#![no_std]
#![no_main]

use defmt::info;
use embassy_executor::Spawner;
use embassy_time::{Duration, Timer};
use esp_backtrace as _; // Panic handler: prints panics over USB
use esp_hal::{
    clock::CpuClock,
    dma_tx_stream_buffer,
    gpio::{Level, Output, OutputConfig},
    i2s::master::{Channels, DataFormat, I2s, TdmConfig},
    time::Rate,
    timer::timg::TimerGroup,
};
use esp_println as _; //   defmt logs over USB (esp-println "defmt-espflash")

use firmware::{
    audio, clips,
    config::{DMA_BUFFER_BYTES, DMA_CHUNK_BYTES, SAMPLE_RATE_HZ},
    power::Amplifier,
};

// App descriptor required by the ESP-IDF bootloader
esp_bootloader_esp_idf::esp_app_desc!();

#[esp_rtos::main]
async fn main(_spawner: Spawner) -> ! {
    // ── Init ────────────────────────────────────────────────────────────
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    // Start the async runtime (esp-rtos 0.4: timer + software interrupt)
    let timg0 = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timg0.timer0, peripherals.FROM_CPU_INTR0);

    info!("Voice Button: Phase 1 (boot sound)");

    // ── Amp enable: D3 / GPIO5 → SD. Starts Low = off ───────────────────
    let mut amplifier = Amplifier::new(Output::new(
        peripherals.GPIO5,
        Level::Low,
        OutputConfig::default(),
    ));

    // ── I2S: 16 kHz, 16-bit stereo frames, Philips format ───────────────
    // (Clips are mono; audio.rs duplicates each sample to L and R.)
    let i2s = I2s::new(
        peripherals.I2S0,
        peripherals.DMA_CH0,
        TdmConfig::new_tdm_philips()
            .with_sample_rate(Rate::from_hz(SAMPLE_RATE_HZ))
            .with_data_format(DataFormat::Data16Channel16)
            .with_channels(Channels::STEREO),
    )
    .expect("Invalid I2S configuration")
    .into_async();

    let i2s_tx = i2s
        .i2s_tx
        .with_bclk(peripherals.GPIO6) //  D4  → BCLK
        .with_ws(peripherals.GPIO7) //    D5  → LRC
        .with_dout(peripherals.GPIO10) // D10 → DIN
        .build();

    // DMA stream buffer (~256 ms of audio)
    let buffer = dma_tx_stream_buffer!(DMA_BUFFER_BYTES, DMA_CHUNK_BYTES);

    // ── Play the boot sound once ────────────────────────────────────────
    amplifier.on().await;
    audio::play_clip(i2s_tx, buffer, clips::BOOT).await;
    amplifier.off();

    // ── Idle (Phase 2 replaces this with deep sleep) ────────────────────
    loop {
        info!("Idle. Press RESET (R) to hear the boot sound again");
        Timer::after(Duration::from_secs(5)).await;
    }
}
