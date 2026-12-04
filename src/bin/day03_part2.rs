use std::time::Instant;

const DAY: u8 = 3;

fn solve(_input: &str) -> i64 {
    todo!()
}

fn main() {
    let input = aoc_2026::read_input(DAY);
    let t = Instant::now();
    println!("Day {DAY} Part 2: {} ({:?})", solve(&input), t.elapsed());
}
