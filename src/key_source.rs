//! Resolves the secret key for an operation.
//!
//! The original implementation only accepted a key typed directly on the
//! command line, which leaks the secret into shell history and into the
//! process list (visible to other local users via `ps aux`) for as long
//! as the process runs. This module adds two lower-exposure alternatives,
//! tried in this priority order:
//!
//! 1. `--key-file <path>`  — read the key from a file.
//! 2. `--key <value>`      — the original, most exposed option.
//! 3. `FILECRYPT_KEY` env var — convenient for scripts/CI, still visible
//!    to other processes owned by the same user but not to `ps aux`.
//!
//! `clap`'s `conflicts_with` ensures `--key` and `--key-file` can't both
//! be supplied at once, so there's no ambiguity about which the user
//! intended.

use crate::error::{CryptoError, IoResultExt};
use std::fs;
use std::path::PathBuf;

/// Environment variable used as a fallback key source.
pub const KEY_ENV_VAR: &str = "FILECRYPT_KEY";

/// Resolves the key to use for an encrypt/decrypt operation.
///
/// Returns [`CryptoError::EmptyKey`] if no source yields a non-empty key,
/// and [`CryptoError::EmptyKeyFile`] specifically when `--key-file` points
/// at a file that is empty (once a trailing newline is stripped).
pub fn resolve_key(
    key: &Option<String>,
    key_file: &Option<PathBuf>,
) -> Result<String, CryptoError> {
    if let Some(path) = key_file {
        let contents = fs::read_to_string(path).with_path(path)?;
        let trimmed = contents.trim_end_matches(['\n', '\r']);
        return if trimmed.is_empty() {
            Err(CryptoError::EmptyKeyFile(path.clone()))
        } else {
            Ok(trimmed.to_string())
        };
    }

    if let Some(k) = key {
        return if k.is_empty() {
            Err(CryptoError::EmptyKey)
        } else {
            Ok(k.clone())
        };
    }

    match std::env::var(KEY_ENV_VAR) {
        Ok(k) if !k.is_empty() => Ok(k),
        _ => Err(CryptoError::EmptyKey),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn prefers_key_file_over_inline_key() {
        let mut tmp = std::env::temp_dir();
        tmp.push(format!("filecrypt-keytest-{}.key", std::process::id()));
        {
            let mut file = fs::File::create(&tmp).unwrap();
            writeln!(file, "from-file").unwrap();
        }

        // Note: clap's `conflicts_with` stops a user from passing both
        // `--key` and `--key-file` at once; `resolve_key` itself doesn't
        // enforce that, so this also documents that if it were called
        // with both set, the file source takes priority.
        let resolved = resolve_key(&Some("from-arg".to_string()), &Some(tmp.clone())).unwrap();
        assert_eq!(resolved, "from-file");

        let _ = fs::remove_file(&tmp);
    }

    #[test]
    fn empty_key_file_is_rejected() {
        let mut tmp = std::env::temp_dir();
        tmp.push(format!("filecrypt-keytest-empty-{}.key", std::process::id()));
        fs::write(&tmp, "\n").unwrap();

        let result = resolve_key(&None, &Some(tmp.clone()));
        assert!(matches!(result, Err(CryptoError::EmptyKeyFile(_))));

        let _ = fs::remove_file(&tmp);
    }

    #[test]
    fn empty_inline_key_is_rejected() {
        let result = resolve_key(&Some(String::new()), &None);
        assert!(matches!(result, Err(CryptoError::EmptyKey)));
    }

    #[test]
    fn no_source_is_rejected() {
        // SAFETY: no other test in this process relies on FILECRYPT_KEY
        // being set, so clearing it here is safe.
        unsafe {
            std::env::remove_var(KEY_ENV_VAR);
        }
        let result = resolve_key(&None, &None);
        assert!(matches!(result, Err(CryptoError::EmptyKey)));
    }
}
