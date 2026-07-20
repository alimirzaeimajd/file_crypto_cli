//! Command-line argument schema, defined declaratively with `clap`'s
//! derive API.
//!
//! `Encrypt` and `Decrypt` previously duplicated the same three fields
//! (`input`, `output`, `key`) verbatim. They're now expressed as a single
//! shared [`FileArgs`] struct so the fields, their docs, and their
//! validation live in exactly one place.

use clap::{Args, Parser, Subcommand};
use std::path::PathBuf;

/// FileCrypt: a streaming XOR-cipher CLI for encrypting and decrypting
/// files.
///
/// # Security
/// This tool applies a repeating-key XOR cipher for demonstration
/// purposes. It is **not** cryptographically secure — see the README for
/// details — and should not be used to protect data you actually care
/// about keeping secret.
#[derive(Parser, Debug)]
#[command(name = "FileCrypt")]
#[command(author = "Ali Mirzaei Majd")]
#[command(version = "1.0")]
#[command(
    about = "A fast, streaming XOR-cipher CLI for encrypting and decrypting files (educational — not cryptographically secure).",
    long_about = None
)]
pub struct Cli {
    /// The subcommand to execute (encrypt or decrypt).
    #[command(subcommand)]
    pub command: Commands,
}

/// Enumeration of all available commands in the CLI.
#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Encrypts a target file using a provided secret key.
    Encrypt(FileArgs),
    /// Decrypts a target file using the original secret key.
    ///
    /// Because the underlying cipher is symmetric, this performs the
    /// exact same byte transformation as `encrypt`.
    Decrypt(FileArgs),
}

/// Arguments shared by both `encrypt` and `decrypt`.
#[derive(Args, Debug)]
pub struct FileArgs {
    /// Path to the input file.
    #[arg(short, long)]
    pub input: PathBuf,

    /// Path where the resulting file will be written.
    #[arg(short, long)]
    pub output: PathBuf,

    /// The secret key (password), given directly on the command line.
    ///
    /// Warning: on most systems this becomes visible in your shell
    /// history and to other users via the process list (e.g. `ps aux`)
    /// for as long as the command runs. Prefer `--key-file` or the
    /// `FILECRYPT_KEY` environment variable for anything sensitive.
    #[arg(short, long, conflicts_with = "key_file")]
    pub key: Option<String>,

    /// Read the secret key from a file instead of the command line.
    ///
    /// A single trailing newline, if present, is stripped so the file can
    /// be created with a normal text editor without corrupting the key.
    #[arg(long, conflicts_with = "key")]
    pub key_file: Option<PathBuf>,
}
