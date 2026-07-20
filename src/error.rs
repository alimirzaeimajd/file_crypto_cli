//! Custom, path-aware error type for FileCrypt.
//!
//! The original design wrapped `io::Error` directly (`IoError(io::Error)`),
//! which loses all context about *which* file failed. A message like
//! "No such file or directory (os error 2)" is unhelpful when a command
//! touches two paths (input and output) and either one could be the
//! culprit. `CryptoError::Io` instead carries the offending path alongside
//! the underlying error.

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

/// All errors that FileCrypt can produce.
#[derive(Debug)]
pub enum CryptoError {
    /// An I/O error, tagged with the path that caused it.
    Io { path: PathBuf, source: io::Error },
    /// The key supplied via `--key` (or resolved from the environment) was
    /// empty.
    EmptyKey,
    /// The file supplied via `--key-file` was empty (after trimming a
    /// trailing newline).
    EmptyKeyFile(PathBuf),
}

impl fmt::Display for CryptoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CryptoError::Io { path, source } => {
                write!(f, "I/O error on '{}': {source}", path.display())
            }
            CryptoError::EmptyKey => {
                write!(
                    f,
                    "the encryption key cannot be empty (use --key, --key-file, or the FILECRYPT_KEY environment variable)"
                )
            }
            CryptoError::EmptyKeyFile(path) => {
                write!(f, "key file '{}' is empty", path.display())
            }
        }
    }
}

impl std::error::Error for CryptoError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            CryptoError::Io { source, .. } => Some(source),
            CryptoError::EmptyKey | CryptoError::EmptyKeyFile(_) => None,
        }
    }
}

/// Attaches a [`Path`] to an [`io::Result`]'s error, turning it into a
/// [`CryptoError::Io`] in one step.
///
/// Without this helper, every fallible I/O call site would need to repeat
/// `.map_err(|e| CryptoError::Io { path: path.to_path_buf(), source: e })`,
/// which is exactly the kind of duplication that tends to drift out of
/// sync (some call sites remembering to attach a path, others not).
pub trait IoResultExt<T> {
    /// Maps the `io::Error` in `self`, if any, into `CryptoError::Io`
    /// tagged with `path`.
    fn with_path(self, path: &Path) -> Result<T, CryptoError>;
}

impl<T> IoResultExt<T> for io::Result<T> {
    fn with_path(self, path: &Path) -> Result<T, CryptoError> {
        self.map_err(|source| CryptoError::Io {
            path: path.to_path_buf(),
            source,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn io_result_ext_attaches_path() {
        let result: io::Result<()> = Err(io::Error::new(io::ErrorKind::NotFound, "missing"));
        let err = result.with_path(Path::new("/tmp/does-not-exist")).unwrap_err();
        assert_eq!(err.to_string(), "I/O error on '/tmp/does-not-exist': missing");
    }

    #[test]
    fn empty_key_message_mentions_all_sources() {
        let message = CryptoError::EmptyKey.to_string();
        assert!(message.contains("--key"));
        assert!(message.contains("--key-file"));
        assert!(message.contains("FILECRYPT_KEY"));
    }
}
