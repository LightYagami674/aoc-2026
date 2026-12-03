# Advent of Code 2026

Domain language for the Advent of Code 2026 Rust repository and its daily preparation and learning workflow.

## Language

**Day Template**:
The blank Rust solution file generated for a single part of an Advent of Code day, ready for the solver to implement `solve`.
_Avoid_: boilerplate, stub, scaffold

**Personal Input**:
The user-specific puzzle dataset fetched from Advent of Code for a single day, kept out of version control.
_Avoid_: input file, test data, puzzle data

**Puzzle Statement**:
The local Markdown copy of a day's Advent of Code problem description (Part 1 initially, updated with Part 2 on refresh), kept out of version control.
_Avoid_: prompt, spec, problem text

**Daily Lesson**:
A short, interactive HTML lesson teaching one or two Rust language or standard library concepts relevant to the day's puzzle using unrelated examples and zero puzzle hints.
_Avoid_: tutorial, hint, walkthrough

**Reference Sheet**:
A concise, print-friendly HTML cheat sheet distilling durable Rust syntax or standard library patterns from Daily Lessons.
_Avoid_: notes, docs, summary

**Learning Record**:
A numbered Markdown note capturing established Rust understanding, prior knowledge, or corrected misconceptions used to calibrate future Daily Lessons.
_Avoid_: log, journal, progress report

**Session Token**:
The Advent of Code authentication cookie stored privately outside the repository to fetch Personal Inputs and Part 2 Puzzle Statements.
_Avoid_: API key, secret, password
