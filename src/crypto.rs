//! The core streaming XOR cipher and the file-level orchestration around
//! it (opening files, writing atomically, and reporting bytes processed).
//!
//! # Security note
//!
//! A repeating-key XOR cipher is **not** cryptographically secure: it is
//! vulnerable to frequency analysis and is trivially broken by a
//! known-plaintext attack (XOR-ing any known plaintext byte with its
//! ciphertext immediately recovers a key byte). This module exists to
//! demonstrate Rust I/O, ownership, and error-handling patterns — not to
//! protect data that actually needs to stay secret. For real
//! confidentiality, use an audited, authenticated cipher such as
//! AES-256-GCM or ChaCha20-Poly1305 (e.g. via the `aes-gcm` or
//! `chacha20poly1305` crates).

use crate::error::{CryptoError, IoResultExt};
use std::fs::{self, File};
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};

/// Size of the streaming read/write buffer.
///
/// The original implementation used 4 KiB. 64 KiB cuts the number of
/// `read`/`write` syscalls by 16x for large files while still being a
/// negligible amount of stack space, which noticeably improves throughput
/// on multi-gigabyte inputs without giving up the "never load the whole
/// file into memory" guarantee.
const BUFFER_SIZE: usize = 64 * 1024;

/// Applies a repeating-key XOR cipher to every byte read from `reader`,
/// writing the result to `writer` in fixed-size chunks so that arbitrarily
/// large inputs never need to be held in memory all at once.
///
/// Because XOR is its own inverse, calling this function twice with the
/// same key recovers the original bytes — so the same function serves
/// both encryption and decryption.
///
/// Returns the total number of bytes processed.
///
/// # Panics
/// Panics if `key` is empty, since that would make the wrapping key index
/// (`% key.len()`) divide by zero. Callers are expected to validate the
/// key before calling this function (see [`process_file`]).
pub fn xor_stream<R: Read, W: Write>(mut reader: R, mut writer: W, key: &[u8]) -> io::Result<u64> {
    assert!(!key.is_empty(), "xor_stream requires a non-empty key");

    let mut buffer = [0u8; BUFFER_SIZE];
    let mut key_index = 0usize;
    let mut total_bytes = 0u64;

    loop {
        let bytes_read = reader.read(&mut buffer)?;
        if bytes_read == 0 {
            break; // EOF
        }

        for byte in &mut buffer[..bytes_read] {
            *byte ^= key[key_index];
            key_index = (key_index + 1) % key.len();
        }

        writer.write_all(&buffer[..bytes_read])?;
        total_bytes += bytes_read as u64;
    }

    writer.flush()?;
    Ok(total_bytes)
}

/// Encrypts or decrypts `input_path` into `output_path` using `key` (the
/// cipher is symmetric, so the operation is identical either way).
///
/// The transformed bytes are written to a temporary file next to
/// `output_path` and only renamed into place once the entire input has
/// been processed successfully. This has two benefits over writing
/// directly to `output_path`:
///
/// * A failure partway through (disk full, permission error, the process
///   being killed) never leaves a half-written or truncated file at
///   `output_path`; the original destination is untouched until the
///   rename, which is effectively instantaneous.
/// * It is safe to use the same path for both `input_path` and
///   `output_path` ("encrypt in place"). The previous implementation used
///   `File::create(output_path)`, which truncates the file immediately —
///   if `input_path == output_path`, the source data was destroyed before
///   it had been read. Writing to a temporary file first means the
///   source is fully read (and closed) before the destination is ever
///   touched.
pub fn process_file(input_path: &Path, output_path: &Path, key: &str) -> Result<u64, CryptoError> {
    if key.is_empty() {
        return Err(CryptoError::EmptyKey);
    }

    let input_file = File::open(input_path).with_path(input_path)?;
    let reader = BufReader::new(input_file);

    let tmp_path = temp_output_path(output_path);
    let result = write_via_temp_file(reader, &tmp_path, key.as_bytes());

    match result {
        Ok(bytes_processed) => {
            fs::rename(&tmp_path, output_path).with_path(output_path)?;
            Ok(bytes_processed)
        }
        Err(err) => {
            // Best-effort cleanup: an error here would just obscure the
            // original, more important error, so it's intentionally
            // ignored.
            let _ = fs::remove_file(&tmp_path);
            Err(err)
        }
    }
}

/// Opens `tmp_path` for writing and streams the cipher output into it.
/// Kept separate from [`process_file`] so the "read fully, then rename"
/// control flow above stays easy to follow.
fn write_via_temp_file<R: Read>(reader: R, tmp_path: &Path, key: &[u8]) -> Result<u64, CryptoError> {
    let tmp_file = File::create(tmp_path).with_path(tmp_path)?;
    let writer = BufWriter::new(tmp_file);
    xor_stream(reader, writer, key).with_path(tmp_path)
}

/// Builds a sibling path for the temporary file used while writing, e.g.
/// `secret.enc` -> `secret.enc.filecrypt-tmp`. Keeping the temp file in
/// the same directory as the final destination ensures the later
/// `fs::rename` is a same-filesystem rename, which is atomic on every
/// major OS.
fn temp_output_path(output_path: &Path) -> PathBuf {
    let mut file_name = output_path.as_os_str().to_owned();
    file_name.push(".filecrypt-tmp");
    PathBuf::from(file_name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn xor_round_trip_recovers_original_bytes() {
        let original = b"The quick brown fox jumps over the lazy dog.".to_vec();
        let key = b"key";

        let mut encrypted = Vec::new();
        xor_stream(Cursor::new(&original), &mut encrypted, key).unwrap();
        assert_ne!(encrypted, original);

        let mut decrypted = Vec::new();
        xor_stream(Cursor::new(&encrypted), &mut decrypted, key).unwrap();
        assert_eq!(decrypted, original);
    }

    #[test]
    fn empty_input_produces_empty_output() {
        let mut output = Vec::new();
        let bytes = xor_stream(Cursor::new(&b""[..]), &mut output, b"key").unwrap();
        assert_eq!(bytes, 0);
        assert!(output.is_empty());
    }

    #[test]
    fn handles_input_spanning_multiple_buffers() {
        // BUFFER_SIZE is 64 KiB; use an input several times larger so the
        // read loop and key-index wraparound are both exercised across
        // buffer boundaries.
        let original: Vec<u8> = (0..200_000u32).map(|i| (i % 251) as u8).collect();
        let key = b"a-longer-key-used-to-exercise-wraparound";

        let mut encrypted = Vec::new();
        let bytes = xor_stream(Cursor::new(&original), &mut encrypted, key).unwrap();
        assert_eq!(bytes as usize, original.len());

        let mut decrypted = Vec::new();
        xor_stream(Cursor::new(&encrypted), &mut decrypted, key).unwrap();
        assert_eq!(decrypted, original);
    }

    #[test]
    #[should_panic(expected = "non-empty key")]
    fn empty_key_panics_rather_than_dividing_by_zero() {
        let mut output = Vec::new();
        let _ = xor_stream(Cursor::new(&b"data"[..]), &mut output, b"");
    }
}
