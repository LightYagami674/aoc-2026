# Advent of Code 2026 (Rust)

Solving Advent of Code 2026 in pure-`std` Rust with automated daily puzzle prep and spoiler-free Rust lessons.

## Layout

- `src/bin/dayXX_part1.rs`, `src/bin/dayXX_part2.rs` — Your solution files (generated as blank Day Templates per part)
- `src/lib.rs` — Shared helpers (`read_input(day)`)
- `src/bin/fetch.rs` — Pure-`std` Rust fetcher for inputs, puzzle Markdown, and per-part Day Templates
- `learn/` — Stateful Rust learning workspace (Daily Lessons, Reference Sheets, Learning Records)
- `inputs/` & `puzzles/` — Gitignored Personal Inputs and local Puzzle Statements

## One-Time Setup

Store your Advent of Code Session Token privately in `~/.config/aoc/session.env` (`chmod 600`):

```bash
mkdir -p ~/.config/aoc && chmod 700 ~/.config/aoc
printf "AOC_SESSION='%s'\n" "<your-session-cookie>" > ~/.config/aoc/session.env
chmod 600 ~/.config/aoc/session.env
```

## Daily Workflow

```bash
# Fetch today's (Dec 1–25 EST) input, puzzle statement, and blank Part 1 Day Template:
cargo run --bin fetch

# Or target a specific day:
cargo run --bin fetch -- 1

# Run Part 1 on your personal input:
cargo run --bin day01_part1

# After submitting Part 1, pull Part 2 into puzzles/day01.md and generate src/bin/day01_part2.rs:
cargo run --bin fetch -- 1 --refresh

# Run Part 2 on your personal input:
cargo run --bin day01_part2
```

## Daily Automation

The Antigravity automation **AoC 2026 Daily Prep & Rust Lesson** runs daily Dec 1–25 at `10:35 AM Asia/Kolkata` (`CRON_TZ=Asia/Kolkata 35 10 1-25 12 *`), fetches the day's files, and authors a spoiler-free Daily Lesson in `learn/lessons/`.
