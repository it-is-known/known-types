// This is free and unencumbered software released into the public domain.

//! This crate provides well-known types for Luma APIs.
//!
//! ```edition2024
//! use known_types_luma::*;
//! ```

#![no_std]
#![deny(unsafe_code)]
#![deny(missing_debug_implementations)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::alloc_instead_of_core)]

//#[cfg(doctest)]
//#[doc = include_str!("../README.md")]
//pub struct ReadmeDoctests;

#[cfg(feature = "alloc")]
extern crate alloc;

#[cfg(feature = "std")]
extern crate std;

#[cfg(feature = "alloc")]
mod handle;
#[cfg(feature = "alloc")]
pub use handle::*;

#[cfg(feature = "alloc")]
mod id;
#[cfg(feature = "alloc")]
pub use id::*;

#[cfg(feature = "alloc")]
mod key;
#[cfg(feature = "alloc")]
pub use key::*;
