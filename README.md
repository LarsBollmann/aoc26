## Advent of Code 2026 in Rust

- `scripts/new-day {day}`: create `src/bin/{day}.rs` from `templates/day.rs`, plus an empty `data/examples/{day}.txt`
- `cargo try {day}`: run the tests against the example in `data/examples/{day}.txt`
- `cargo solve {day}`: run on the real input (release build, with timings). The input is downloaded from adventofcode.com on first run and cached in `data/inputs/{day}.txt`. Set `AOC_SESSION` to your session cookie in the environment or in `.env`.
