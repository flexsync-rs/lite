#![doc = include_str!("../README.md")]
#![no_std]
// The following attributes enforce `nightly`.
//

// This serves to _intentionally_ make _old_ `+LITE` and `+NIGHTLY` versions of `lite` crate
// automatically _fail_ on `stable` Rust, if
//
// - those versions (such old `+LITE` or `+NIGHTLY` versions of `lite` crate) were _accidentally_
// left unyanked long enough so that their required Rust version became `stable`; or
// - if a dependent/consumer stored an old Cargo.lock file _and_ uses an unpinned Rust toolchain.
//
// Either way: You chose `nightly`, you keep up to date.
//
// If you are making your library crate `lite`-enabled/`lite`-compatible, you do _not_ need to copy
// this. You should be able to re-use same `lib.rs` (and other source files) for all three versions
// of your crate (`+FULL`, +LITE` and `+NIGHTLY`).
#![allow(unstable_features)]
#![allow(internal_features)]
#![allow(unused_features)]
#![feature(sized_hierarchy)] // https://github.com/rust-lang/rust/issues/144404
#![feature(const_destruct)] // https://github.com/rust-lang/rust/issues/133214
#![feature(unsafe_unpin)] // https://github.com/rust-lang/rust/issues/125735

mod root;

pub use root::*;

/// Whether on a `+LITE` version (as opposed to `+FULL` or `+NIGHTLY`).
pub const ON_LITE: bool = true;
