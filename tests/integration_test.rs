//! Integration tests exercising `file_crypto_cli` as an external consumer
//! would: through its public library API only, with real files on disk.

use file_crypto_cli::crypto::process_file;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// Builds a unique path inside the OS temp directory so parallel test
/// runs (and repeated runs of the test suite) never collide.
fn unique_temp_path(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!(
        "filecrypt-test-{label}-{}-{nanos}",
        std::process::id()
    ))
}

#[test]
fn encrypt_then_decrypt_round_trip() {
    let input_path = unique_temp_path("input");
    let encrypted_path = unique_temp_path("encrypted");
    let decrypted_path = unique_temp_path("decrypted");
    let wrong_path = unique_temp_path("wrong-key");

    let original = b"Integration test payload: the quick brown fox.".repeat(1000);
    fs::write(&input_path, &original).unwrap();

    process_file(&input_path, &encrypted_path, "correct-horse-battery-staple").unwrap();
    let encrypted = fs::read(&encrypted_path).unwrap();
    assert_ne!(encrypted, original, "ciphertext must differ from plaintext");

    process_file(&encrypted_path, &decrypted_path, "correct-horse-battery-staple").unwrap();
    let decrypted = fs::read(&decrypted_path).unwrap();
    assert_eq!(decrypted, original, "decrypting with the correct key must recover the original");

    process_file(&encrypted_path, &wrong_path, "a-completely-different-key").unwrap();
    let wrong = fs::read(&wrong_path).unwrap();
    assert_ne!(wrong, original, "decrypting with the wrong key must not recover the original");

    for path in [&input_path, &encrypted_path, &decrypted_path, &wrong_path] {
        let _ = fs::remove_file(path);
    }
}

#[test]
fn empty_key_is_rejected_before_touching_the_filesystem() {
    let input_path = unique_temp_path("empty-key-input");
    let output_path = unique_temp_path("empty-key-output");
    fs::write(&input_path, b"data").unwrap();

    let result = process_file(&input_path, &output_path, "");
    assert!(result.is_err());
    assert!(!output_path.exists(), "no output file should be created for a rejected key");

    let _ = fs::remove_file(&input_path);
}

#[test]
fn missing_input_file_reports_the_offending_path() {
    let input_path = unique_temp_path("does-not-exist");
    let output_path = unique_temp_path("missing-input-output");

    let err = process_file(&input_path, &output_path, "some-key").unwrap_err();
    let message = err.to_string();
    assert!(
        message.contains(&input_path.display().to_string()),
        "error message should mention the missing input path, got: {message}"
    );
}

#[test]
fn in_place_encrypt_and_decrypt_does_not_corrupt_data() {
    // Regression test for the truncation bug: encrypting/decrypting a
    // file "in place" (same input and output path) must not destroy the
    // source before it has been fully read. This is only safe because
    // `process_file` writes to a temporary file and renames it into place
    // only after the read has completed.
    let path = unique_temp_path("in-place");
    let original = b"in-place round trip payload, repeated. ".repeat(50);
    fs::write(&path, &original).unwrap();

    process_file(&path, &path, "some-key").unwrap();
    let after_encrypt = fs::read(&path).unwrap();
    assert_ne!(after_encrypt, original);

    process_file(&path, &path, "some-key").unwrap();
    let after_decrypt = fs::read(&path).unwrap();
    assert_eq!(after_decrypt, original);

    let _ = fs::remove_file(&path);
}

#[test]
fn no_leftover_temp_file_after_a_failed_run() {
    // If the output directory doesn't exist, writing the temp file fails;
    // process_file should clean up rather than leaving a stray
    // `*.filecrypt-tmp` file behind.
    let input_path = unique_temp_path("cleanup-input");
    fs::write(&input_path, b"data").unwrap();

    let bogus_output = std::env::temp_dir()
        .join("filecrypt-nonexistent-dir-xyz")
        .join("output.enc");
    let tmp_sibling = {
        let mut name = bogus_output.as_os_str().to_owned();
        name.push(".filecrypt-tmp");
        PathBuf::from(name)
    };

    let result = process_file(&input_path, &bogus_output, "some-key");
    assert!(result.is_err());
    assert!(!tmp_sibling.exists());

    let _ = fs::remove_file(&input_path);
}
