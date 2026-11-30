#![doc = include_str!("../README.md")]
#![no_std]

mod root;

pub use root::*;

/// Whether on a `+LITE` version (as opposed to `+FULL` or `+NIGHTLY`).
pub const ON_LITE: bool = false;
