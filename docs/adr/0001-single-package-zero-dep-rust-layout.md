# Single-Package, Zero-Dependency Rust Layout

We structure `aoc-2026` as a single Cargo package with per-part binaries (`src/bin/dayXX_part1.rs` and `src/bin/dayXX_part2.rs`), shared helpers in `src/lib.rs`, and a pure-`std` fetcher binary (`src/bin/fetch.rs`) that invokes `/usr/bin/curl` rather than using a multi-crate Cargo workspace or external HTTP crates / `aoc-cli`. This keeps compile times near-instant, avoids external dependency churn while learning core Rust `std`, and isolates `fetch` from solution crates without extra `Cargo.toml` boilerplate.
