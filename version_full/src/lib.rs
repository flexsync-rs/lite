#![doc = include_str!("../../README.md")]
#![no_std]

mod central;

pub use central::*;

/// Whether on a `+LITE` version (as opposed to `+FULL` or `+NIGHTLY`).
pub const ON_LITE: bool = false;
