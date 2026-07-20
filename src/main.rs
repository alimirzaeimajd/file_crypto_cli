use clap::{Parser, Subcommand};
use std::fmt;
use std::fs::File;
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::time::Instant;

/// Defines the structure of our Command-Line Interface using 'clap'.
#[derive(Parser, Debug)]
#[command(name = "FileCrypt")]
#[command(author = "Ali Mirzaei Majd")]
#[command(version = "1.0")]
#[command(about = "A fast and secure CLI tool for file encryption and decryption", long_about = None)]
struct Cli {
    /// The subcommand to execute (Encrypt or Decrypt)
    #[command(subcommand)]
    command: Commands,
}

/// Enumeration of all available commands in the CLI.
#[derive(Subcommand, Debug)]
enum Commands {
    /// Encrypts a target file using a provided secret key
    Encrypt {
        /// Path to the original input file
        #[arg(short, long)]
        input: PathBuf,

        /// Path where the encrypted file will be saved
        #[arg(short, long)]
        output: PathBuf,

        /// The secret key (password) used for encryption
        #[arg(short, long)]
        key: String,
    },
    /// Decrypts a target file using the original secret key
    Decrypt {
        /// Path to the encrypted input file
        #[arg(short, long)]
        input: PathBuf,

        /// Path where the decrypted file will be saved
        #[arg(short, long)]
        output: PathBuf,

        /// The secret key (password) used for decryption
        #[arg(short, long)]
        key: String,
    },
}

/// A custom error type to demonstrate advanced Error Handling in Rust.
/// This shows how to encapsulate different types of errors (I/O vs. Logic).
#[derive(Debug)]
enum CryptoError {
    IoError(io::Error),
    EmptyKey,
}

/// Implementing the Display trait to provide user-friendly error messages.
impl fmt::Display for CryptoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CryptoError::IoError(err) => write!(f, "File I/O Error occurred: {}", err),
            CryptoError::EmptyKey => write!(f, "Error: The encryption key cannot be empty!"),
        }
    }
}

/// Implementing the standard Error trait for our custom error.
impl std::error::Error for CryptoError {}

/// Implementing the From trait to automatically convert standard I/O errors
/// into our custom CryptoError type using the '?' operator.
impl From<io::Error> for CryptoError {
    fn from(err: io::Error) -> Self {
        CryptoError::IoError(err)
    }
}

fn main() {
    // Parse the command-line arguments provided by the user
    let cli = Cli::parse();

    // Start a timer to measure execution speed (impressive for a university project)
    let start_time = Instant::now();

    // Pattern matching to determine which command was called
    let result = match &cli.command {
        Commands::Encrypt { input, output, key } => {
            println!("🔒 Starting encryption process...");
            process_file(input, output, key)
        }
        Commands::Decrypt { input, output, key } => {
            println!("🔓 Starting decryption process...");
            // Since we use a symmetric XOR cipher, decryption is the exact same mathematical operation as encryption.
            process_file(input, output, key)
        }
    };

    // Handle the final result of the operation safely
    match result {
        Ok(_) => {
            let duration = start_time.elapsed();
            println!("✅ Operation completed successfully in {:?}", duration);
        }
        Err(e) => {
            eprintln!("❌ Operation failed!\nReason: {}", e);
            std::process::exit(1);
        }
    }
}

/// The core function that reads the input file, applies the XOR cipher, and writes to the output.
/// It returns a Result type, ensuring safe error handling without unexpected crashes.
fn process_file(input_path: &Path, output_path: &Path, key: &str) -> Result<(), CryptoError> {
    // Validate the key length to prevent infinite loops or panics
    if key.is_empty() {
        return Err(CryptoError::EmptyKey);
    }

    // Open the input file and wrap it in a BufReader for performance.
    // The '?' operator will automatically return a CryptoError if opening fails.
    let input_file = File::open(input_path)?;
    let mut reader = BufReader::new(input_file);

    // Create the output file and wrap it in a BufWriter.
    let output_file = File::create(output_path)?;
    let mut writer = BufWriter::new(output_file);

    // Convert the string key into a byte array for the XOR operation
    let key_bytes = key.as_bytes();
    let key_len = key_bytes.len();
    let mut key_index = 0;

    // Use a 4KB memory buffer. This ensures we don't load huge files entirely into RAM.
    let mut buffer = [0u8; 4096];

    // Read and process the file chunk by chunk
    loop {
        // Read a chunk of data into the buffer
        let bytes_read = reader.read(&mut buffer)?;

        // If 0 bytes were read, we have reached the End Of File (EOF)
        if bytes_read == 0 {
            break;
        }

        // Apply the XOR cipher to the current chunk of data.
        // We only process up to 'bytes_read' to avoid encrypting empty buffer space.
        for i in 0..bytes_read {
            buffer[i] ^= key_bytes[key_index];
            // Move to the next byte in the key, wrapping around if necessary
            key_index = (key_index + 1) % key_len;
        }

        // Write the processed chunk into the output file
        writer.write_all(&buffer[..bytes_read])?;
    }

    // Ensure all data in the memory buffer is flushed out to the disk
    writer.flush()?;

    Ok(())
}
