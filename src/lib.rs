//! Shared helpers for the daily solutions in `src/bin/`.

use std::fs;
use std::path::PathBuf;

/// Reads `inputs/<day>.txt`, e.g. `inputs/01.txt`.
///
/// Puzzle inputs are personal and not committed; fetch one with `make input DAY=01`.
pub fn read_input(day: u8) -> String {
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "inputs", &format!("{day:02}.txt")]
        .iter()
        .collect();
    fs::read_to_string(&path).unwrap_or_else(|err| {
        panic!(
            "can't read {}: {err}\nFetch it with: make input DAY={day:02}",
            path.display()
        )
    })
}
