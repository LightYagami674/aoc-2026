use std::{collections::HashMap, hash::Hash, time::Instant};

const DAY: u8 = 2;

fn solve(_input: &str) -> i64 {
    let mut char_vec: Vec<char> = Vec::new();
    let mut cntr: HashMap<char, i64> = HashMap::new();

    for c in _input.chars() {
        let count = cntr.entry(c).or_insert(0);
        *count += 1;
    }

    let char_order: Vec<char> = "rvbgyo".chars().collect();

    for c in char_order {
        let rep = cntr.get(&c).copied().unwrap_or(0);
        for _ in 0..rep {
            char_vec.push(c);
        }
    }

    let char_to_pos:HashMap<char, i64> = HashMap::from([
        ('r', 0),
        ('o', 1),
        ('y', 2),
        ('g', 3),
        ('b', 4),
        ('v', 5)
    ]);

    let mut dist = 0_i64;
    let mut cur_pos = 0_i64;

    for c in char_vec {
        let char_pos = char_to_pos[&c];

        if char_pos > cur_pos {
            dist += char_pos - cur_pos;
            cur_pos = char_pos;
        } else {
            dist += char_pos + (6 - cur_pos);
            cur_pos = char_pos;
        }
    }

    dist
}

fn main() {
    let input = aoc_2026::read_input(DAY);
    let t = Instant::now();
    println!("Day {DAY} Part 1: {} ({:?})", solve(&input), t.elapsed());
}
