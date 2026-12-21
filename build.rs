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
use std::path::{Path, PathBuf};

#[path = "build_support/dotenv.rs"]
mod dotenv;

const ENV_FILE: &str = ".env";
const KEY: &str = "TETRIS_API_URL";
const RUSTC_ENV: &str = "TETRIS_DEFAULT_SERVER_URL";

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=build_support/dotenv.rs");
    // Watching a missing `.env` makes cargo consider the crate dirty on every
    // build, so only watch it once it exists.
    if Path::new(ENV_FILE).exists() {
        println!("cargo:rerun-if-changed={ENV_FILE}");
    }
    println!("cargo:rerun-if-env-changed={KEY}");

    let env_value = std::env::var(KEY).ok();
    let env_file = read_env_file();
    let url = dotenv::resolve(env_value.as_deref(), env_file.as_deref(), KEY).unwrap_or_default();

    if url.is_empty() {
        println!(
            "cargo:warning={KEY} is empty or unset (checked the environment and {ENV_FILE}); \
             the app will build without a default server URL. Copy .env.example to .env \
             before building, or touch build.rs if you create it afterwards."
        );
    } else if !(url.starts_with("https://") || url.starts_with("http://")) {
        println!("cargo:warning={KEY} should start with http:// or https://: {url}");
    }

    println!("cargo:rustc-env={RUSTC_ENV}={url}");
}

fn read_env_file() -> Option<String> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(ENV_FILE);
    fs::read_to_string(path).ok()
}
