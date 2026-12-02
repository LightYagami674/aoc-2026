use std::fs;

/// Reads the personal puzzle input for the given Advent of Code day (1..=25).
pub fn read_input(day: u8) -> String {
    let path = format!("inputs/day{day:02}.txt");
    fs::read_to_string(&path).unwrap_or_else(|err| {
        panic!("Missing {path} — run 'cargo run --bin fetch -- {day}' first ({err})")
    })
}
