pub mod input;

use std::fmt::Display;
use std::time::Instant;

/// Run `f`, print its result with how long it took, and return the result.
pub fn timed<T: Display>(label: &str, f: impl FnOnce() -> T) -> T {
    let start = Instant::now();
    let result = f();
    println!("{label}: {result}  ({:.2?})", start.elapsed());
    result
}
