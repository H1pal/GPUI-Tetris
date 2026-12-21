//! Injects the API server URL into the binary at compile time.
//!
//! The deployed address is deliberately *not* written in `src/`: it is read
//! from the `TETRIS_API_URL` environment variable (CI, release builds) or from
//! a `.env` file next to this manifest (local development) and passed to the
//! crate through `cargo:rustc-env`.
//!
//! A desktop binary cannot read a secret at runtime, so this is configuration,
//! not secrecy: the value ends up inside the executable.

use std::fs;
use std::path::PathBuf;

#[path = "build_support/dotenv.rs"]
mod dotenv;

const ENV_FILE: &str = ".env";
const KEY: &str = "TETRIS_API_URL";
const RUSTC_ENV: &str = "TETRIS_DEFAULT_SERVER_URL";

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=build_support/dotenv.rs");
    println!("cargo:rerun-if-changed={ENV_FILE}");
    println!("cargo:rerun-if-env-changed={KEY}");

    let url = std::env::var(KEY)
        .ok()
        .and_then(|raw| dotenv::normalize(&raw))
        .or_else(env_file_value)
        .unwrap_or_default();

    if url.is_empty() {
        println!(
            "cargo:warning={KEY} is not set (checked the environment and {ENV_FILE}); \
             the app will build without a default server URL. Copy .env.example to .env."
        );
    }

    println!("cargo:rustc-env={RUSTC_ENV}={url}");
}

fn env_file_value() -> Option<String> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(ENV_FILE);
    let contents = fs::read_to_string(path).ok()?;
    dotenv::lookup(&contents, KEY)
}
