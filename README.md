# Advent of Code 2026 (Rust)

Solving Advent of Code 2026 in pure-`std` Rust with automated daily puzzle prep and spoiler-free Rust lessons.

## Layout

- `src/bin/dayXX.rs` — Your solution files (generated as blank Day Templates)
- `src/lib.rs` — Shared helpers (`read_input(day)`)
- `src/bin/fetch.rs` — Pure-`std` Rust fetcher for inputs, puzzle Markdown, and Day Templates
- `scripts/setup-aoc-cookie.sh` — Interactive setup wizard for your Advent of Code Session Token
- `learn/` — Stateful Rust learning workspace (Daily Lessons, Reference Sheets, Learning Records)
- `inputs/` & `puzzles/` — Gitignored Personal Inputs and local Puzzle Statements

## One-Time Setup

Run the interactive cookie wizard to store and verify your Advent of Code Session Token in `~/.config/aoc/session.env` (`0600`):

```bash
./scripts/setup-aoc-cookie.sh
```

## Daily Workflow

```bash
# Fetch today's (Dec 1–25 EST) input, puzzle statement, and blank Day Template:
cargo run --bin fetch

# Or target a specific day:
cargo run --bin fetch -- 1

# After solving Part 1, pull Part 2 into puzzles/day01.md without touching your Rust code:
cargo run --bin fetch -- 1 --refresh

# Run unit tests (paste the example input into EXAMPLE first):
cargo test --bin day01

# Run on your personal input:
cargo run --bin day01
```

## Daily Automation

The Antigravity automation **AoC 2026 Daily Prep & Rust Lesson** runs daily Dec 1–25 at `10:35 AM Asia/Kolkata` (`CRON_TZ=Asia/Kolkata 35 10 1-25 12 *`), fetches the day's files, and authors a spoiler-free Daily Lesson in `learn/lessons/`.
