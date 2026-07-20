# FileCrypt CLI 🔒

A high-performance, lightweight, and memory-safe Command-Line Interface (CLI) tool written in Rust for encrypting and decrypting files. Built with a focus on speed, safety, and efficiency, this project demonstrates core advanced concepts of the Rust programming language, including safe concurrency preparation, custom error handling, and optimized stream I/O.

---

## 🚀 Features

- **Memory Efficient:** Processes files in optimized 4KB chunks using `BufReader` and `BufWriter`. It can handle multi-gigabyte files without overloading your system's RAM.
- **Robust Error Handling:** Uses a custom `CryptoError` type coupled with Rust's explicit `Result` and `Option` paradigms to guarantee the application never crashes unexpectedly.
- **Symmetric XOR Cipher:** Implements a fast, low-level byte-manipulation stream cipher that is highly performant.
- **Modern CLI UX:** Powered by `clap` (v4), providing automatic help menus, input validation, and clear error messaging directly in the terminal.
- **Performance Benchmarking:** Displays the exact execution time down to microseconds upon successful completion.

---

## 📥 Comprehensive Installation & Setup Guide

Follow these steps to set up the environment and get the project running locally on your machine from scratch.

### Step 1: Install the Rust Toolchain

Before cloning the project, you need the Rust compiler (`rustc`) and package manager (`cargo`) installed.

1. Visit the official Rust installer website: [https://rustup.rs/](https://rustup.rs/)
2. **Windows users:** Download and run `rustup-init.exe`. (If prompted, make sure you have _Visual Studio C++ Build Tools_ installed as requested by the installer).
3. **macOS/Linux users:** Run the provided curl command in your terminal.
4. Restart your terminal and verify the installation by running:
   ```bash
   rustc --version
   cargo --version
   ```

### Step 2: Clone the Repository

Clone this repository from GitHub and navigate into the root directory:

```bash
git clone [https://github.com/alimirzaeimajd/file_crypto_cli.git](https://github.com/alimirzaeimajd/file_crypto_cli.git)
cd file_crypto_cli
```

### Step 3: Initialize and Verify Structure

Ensure your project contains the following essential files in this exact structure:

file_crypto_cli/
├── Cargo.toml # Dependency and metadata configuration
└── src/
└── main.rs # Source code containing CLI logic and cipher implementation

### Step 4: Build the Project

To compile the project and download the necessary dependencies automatically, run:

```bash
cargo build --release
```

_Note: The_ `--release` _flag applies heavy compiler optimizations, resulting in a blisteringly fast executable located inside_ `target/release/`.

---

## 💻 Usage & How it Works

You can interact with the tool using `cargo run --` during development, which automatically builds and runs the commands in one step.

### 1. 🔒 Encrypting a File

To encrypt a file, use the `encrypt` subcommand. You must provide the input file path, the desired output path, and a secret key (password).

```bash
cargo run -- encrypt --input path/to/document.txt --output path/to/secret.enc --key "MySecretPassword"
```

_This takes your original document and generates a completely encrypted, unreadable file named_ `secret.enc`.

### 2. 🔓 Decrypting a File

To decrypt the file back to its original state, use the `decrypt` subcommand with the exact same secret key.

```bash
cargo run -- decrypt --input path/to/secret.enc --output path/to/restored.txt --key "MySecretPassword"
```

_This unscrambles_ `secret.enc` _and saves the original readable contents into_ `restored.txt`.

### 3. ❓ Viewing Help Instructions

`clap` automatically generates full CLI documentation. To view all flags and options, run:

```bash
cargo run -- --help
```

---

## 🧠 Technical Highlights (Academic Context)

This project was built to explore and showcase the primary safety guarantees of Rust:

1. **Ownership & Borrowing**: Efficiently passes file references (`&Path`) and keys (`&str`) without duplicating data in memory.

2. **The** `From` **and** `Display` **Traits**: Implements idiomatic error mapping, allowing standard `io::Error` types to safely cast into domain-specific application errors via the `?` operator.

3. **Data Security via Types**: Prevents undefined behavior or common security vulnerabilities (like buffer overflows) inherent in languages like C or C++.
