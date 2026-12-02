use dotenvy::dotenv;
use reqwest::blocking::Client;
use std::{env, fs, path::PathBuf};

const YEAR: u16 = 2026;

/// Paths are relative to the crate root, so binaries work from any directory.
fn data_path(kind: &str, day: usize) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("data")
        .join(kind)
        .join(format!("{day}.txt"))
}

/// Returns the puzzle input, downloading and caching it on first use.
pub fn get_input(day: usize) -> String {
    let path = data_path("inputs", day);
    if let Ok(input) = fs::read_to_string(&path) {
        return input;
    }

    dotenv().ok();
    let session =
        env::var("AOC_SESSION").expect("AOC_SESSION not set (put it in the environment or .env)");

    let response = Client::new()
        .get(format!("https://adventofcode.com/{YEAR}/day/{day}/input"))
        .header("Cookie", format!("session={session}"))
        .header("User-Agent", "aoc26 rust input fetcher")
        .send()
        .expect("Error requesting input");

    // Never cache an error page (puzzle not unlocked yet, expired session, ...).
    let status = response.status();
    let body = response.text().expect("Error reading input");
    if !status.is_success() {
        panic!("\n\nERROR: input download for day {day} failed ({status}): {}", body.trim());
    }

    fs::create_dir_all(path.parent().unwrap()).expect("Error creating inputs directory");
    fs::write(&path, &body).expect("Error writing input");
    body
}

/// Returns the example from data/examples/{day}.txt (created empty if missing).
pub fn get_example(day: usize) -> String {
    let path = data_path("examples", day);
    let input = fs::read_to_string(&path).unwrap_or_else(|_| {
        fs::create_dir_all(path.parent().unwrap()).expect("Error creating examples directory");
        fs::write(&path, "").expect("Error writing example");
        String::new()
    });
    if input.trim().is_empty() {
        panic!(
            "\n\nERROR: No example input found for day {day}. Paste the example input into {}",
            path.display()
        );
    }
    input
}
