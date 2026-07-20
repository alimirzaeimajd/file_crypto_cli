//! Library crate backing the `FileCrypt` binary.
//!
//! Splitting the CLI schema, cipher implementation, key resolution, and
//! error type into a library (instead of burying everything in
//! `main.rs`) gives three concrete benefits:
//!
//! 1. Every piece of logic can be unit- and integration-tested directly,
//!    without going through argument parsing or process exit codes.
//! 2. Each module has one clearly stated responsibility, which makes the
//!    codebase easier to navigate and extend.
//! 3. The cipher and error types could be reused by another front end
//!    (e.g. a future library consumer or GUI) without duplicating code.

pub mod cli;
pub mod crypto;
pub mod error;
pub mod key_source;
