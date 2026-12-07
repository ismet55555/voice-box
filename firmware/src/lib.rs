//! Voice Button library crate
//!
//! The binary (`src/bin/main.rs`) orchestrates; these modules do the work.

#![no_std]

pub mod audio; // I2S streaming player
pub mod clips; // Audio clips embedded in flash
pub mod config; // Tunable constants
pub mod power; // Amplifier enable, button handling, deep sleep
