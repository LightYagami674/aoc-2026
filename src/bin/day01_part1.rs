use std::{cmp::Reverse, collections::HashMap, time::Instant};

const DAY: u8 = 1;

fn solve(_input: &str) -> i64 {
    let mut counter: HashMap<i64, i64> = HashMap::new();

    for line in _input.lines() {
        let id = line.parse::<i64>().expect("valid integer");
        let count = counter.entry(id).or_insert(0);
        *count += 1;
    }

    let mut entries: Vec<(i64, i64)> = counter.into_iter().collect();
    entries.sort_by_key(|&(_, count)| Reverse(count));

    return entries[0].0 * entries[1].0 * entries[2].0;
}

fn main() {
    let input = aoc_2026::read_input(DAY);
    let t = Instant::now();
    println!("Day {DAY} Part 1: {} ({:?})", solve(&input), t.elapsed());
}
