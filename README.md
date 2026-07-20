# FileCrypt CLI 🔒

A lightweight, memory-safe Command-Line Interface (CLI) tool written in Rust for encrypting and decrypting files. Built to demonstrate solid Rust fundamentals — streaming I/O, custom error handling, modular architecture, and idiomatic CLI design with `clap`.

> ⚠️ **Security disclaimer**: FileCrypt uses a **repeating-key XOR cipher**. This is fast and simple, but it is **not cryptographically secure** — it is vulnerable to frequency analysis and is trivially broken by anyone who knows (or can guess) even a small amount of the plaintext. Use this project to learn or to lightly obfuscate non-sensitive data, **not** to protect anything that actually matters. For real confidentiality, use an audited authenticated cipher such as AES-256-GCM or ChaCha20-Poly1305.

---

## 🚀 Features

- **Memory efficient:** streams files through a 64 KiB buffer using `BufReader`/`BufWriter`, so multi-gigabyte files never need to fit in RAM.
- **Atomic writes:** output is written to a temporary file and renamed into place only after the whole input has been processed successfully. A failed run never leaves a corrupted or half-written file behind — this is also what makes it safe to encrypt/decrypt a file "in place" (same `--input` and `--output` path).
- **Flexible key sources:** supply the key via `--key`, `--key-file`, or the `FILECRYPT_KEY` environment variable — the latter two avoid putting secrets in your shell history or process list.
- **Robust error handling:** a custom `CryptoError` type reports exactly which file and which problem caused a failure, instead of a bare OS error code.
- **Modern CLI UX:** powered by `clap` (v4) for automatic help menus, input validation, and clear error messages.
- **Tested:** unit tests cover the cipher directly; integration tests exercise the whole read → cipher → atomic-write pipeline, including in-place operations and failure cleanup.

---

## 📁 Project Structure

```
file_crypto_cli/
├── Cargo.toml
├── Cargo.lock
├── README.md
├── src/
│   ├── main.rs         # Thin binary entry point: parses args, prints results
│   ├── lib.rs          # Re-exports the modules below as a library
│   ├── cli.rs          # clap argument/subcommand schema
│   ├── crypto.rs       # The XOR cipher + atomic file read/write orchestration
│   ├── error.rs        # CryptoError and the IoResultExt helper trait
│   └── key_source.rs   # Resolves the key from --key / --key-file / env var
└── tests/
    └── integration_test.rs   # End-to-end tests against the public API
```

Splitting the original single `main.rs` into a library + thin binary means every piece of logic (the cipher, key resolution, error formatting) can be unit-tested in isolation, and the binary itself is just argument parsing and printing.

---

## 📥 Installation & Setup

### Step 1: Install the Rust toolchain

1. Visit [https://rustup.rs/](https://rustup.rs/) and follow the instructions for your OS.
2. **Windows users:** also install the *Visual Studio C++ Build Tools* if prompted by the installer.
3. Restart your terminal and verify:
   ```bash
   rustc --version
   cargo --version
   ```
   This project targets the **2024 edition**, which requires **Rust 1.85 or newer**.

### Step 2: Clone the repository

```bash
git clone https://github.com/alimirzaeimajd/file_crypto_cli.git
cd file_crypto_cli
```

### Step 3: Build

```bash
cargo build --release
```

The optimized binary will be at `target/release/file_crypto_cli` (or `file_crypto_cli.exe` on Windows).

### Step 4: Run the tests

```bash
cargo test
```

---

## 💻 Usage

You can use `cargo run --` during development, or the compiled binary directly after a release build.

### 1. 🔒 Encrypting a file

```bash
cargo run -- encrypt --input path/to/document.txt --output path/to/secret.enc --key "MySecretPassword"
```

### 2. 🔓 Decrypting a file

Because the cipher is symmetric, decryption is the exact same transformation, run with the exact same key:

```bash
cargo run -- decrypt --input path/to/secret.enc --output path/to/restored.txt --key "MySecretPassword"
```

### 3. 🔑 Alternative key sources

Typing a secret directly on the command line leaves it visible in your shell history and, for as long as the process runs, to anyone on the machine who can see the process list (`ps aux`). Two alternatives avoid this:

**From a file:**
```bash
cargo run -- encrypt --input document.txt --output secret.enc --key-file ./secret.key
```

**From an environment variable:**
```bash
export FILECRYPT_KEY="MySecretPassword"
cargo run -- encrypt --input document.txt --output secret.enc
```

`--key` and `--key-file` are mutually exclusive; if neither is given, FileCrypt falls back to `FILECRYPT_KEY`.

### 4. 📝 In-place encryption

Because output is written atomically (to a temp file, then renamed), it's safe to use the same path for both `--input` and `--output`:

```bash
cargo run -- encrypt --input notes.txt --output notes.txt --key "MySecretPassword"
```

### 5. ❓ Help

```bash
cargo run -- --help
cargo run -- encrypt --help
```

---

## 🧠 Technical Highlights

1. **Ownership & borrowing:** file paths and keys are passed as borrowed `&Path`/`&str` wherever possible, avoiding unnecessary copies.
2. **`From`, `Display`, and a small extension trait:** `CryptoError` implements `Display` and `std::error::Error`; the `IoResultExt::with_path` helper attaches file-path context to I/O errors at the call site with a single method call instead of a repeated `map_err` closure.
3. **Atomicity over ad-hoc checks:** rather than special-casing "input equals output," the cipher writes to a temporary sibling file and only renames it into place on success — a single mechanism that both prevents data loss on failure *and* makes in-place operations safe.
4. **Streaming, not buffering the whole file:** a fixed 64 KiB buffer means memory use stays flat regardless of input size.
5. **Data safety via types:** as with the original design, Rust's ownership model rules out the buffer overflows and use-after-free bugs that are common pitfalls in C/C++ file-processing code.
