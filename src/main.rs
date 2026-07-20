//! Binary entry point: parses CLI arguments, resolves the secret key,
//! runs the cipher, and reports the outcome.
//!
//! All real logic lives in the library (`src/lib.rs` and its modules) so
//! it can be unit- and integration-tested independently of argument
//! parsing and process exit codes; `main` itself is just wiring.

use clap::Parser;
use file_crypto_cli::cli::{Cli, Commands};
use file_crypto_cli::error::CryptoError;
use file_crypto_cli::{crypto, key_source};
use std::time::Instant;

fn main() {
    let cli = Cli::parse();
    let start_time = Instant::now();

    match run(&cli) {
        Ok(bytes_processed) => {
            let elapsed = start_time.elapsed();
            println!(
                "✅ Success: processed {} in {elapsed:?}",
                format_bytes(bytes_processed)
            );
        }
        Err(err) => {
            eprintln!("❌ Operation failed: {err}");
            std::process::exit(1);
        }
    }
}

/// Dispatches to the appropriate cipher operation. Kept separate from
/// `main` so it returns a plain `Result` instead of driving `process::exit`
/// itself, which makes it straightforward to unit test if the CLI grows
/// more branching logic in the future.
fn run(cli: &Cli) -> Result<u64, CryptoError> {
    match &cli.command {
        Commands::Encrypt(args) => {
            println!(
                "🔒 Encrypting '{}' -> '{}'",
                args.input.display(),
                args.output.display()
            );
            let key = key_source::resolve_key(&args.key, &args.key_file)?;
            crypto::process_file(&args.input, &args.output, &key)
        }
        Commands::Decrypt(args) => {
            println!(
                "🔓 Decrypting '{}' -> '{}'",
                args.input.display(),
                args.output.display()
            );
            let key = key_source::resolve_key(&args.key, &args.key_file)?;
            crypto::process_file(&args.input, &args.output, &key)
        }
    }
}

/// Formats a byte count as a human-readable string (e.g. `"3.42 MB"`).
fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    if bytes == 0 {
        return "0 B".to_string();
    }

    let mut size = bytes as f64;
    let mut unit_index = 0;
    while size >= 1024.0 && unit_index < UNITS.len() - 1 {
        size /= 1024.0;
        unit_index += 1;
    }

    if unit_index == 0 {
        format!("{bytes} B")
    } else {
        format!("{size:.2} {}", UNITS[unit_index])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_bytes_uses_whole_bytes_below_1024() {
        assert_eq!(format_bytes(0), "0 B");
        assert_eq!(format_bytes(512), "512 B");
    }

    #[test]
    fn format_bytes_picks_the_right_unit() {
        assert_eq!(format_bytes(1024), "1.00 KB");
        assert_eq!(format_bytes(3 * 1024 * 1024), "3.00 MB");
    }
}
