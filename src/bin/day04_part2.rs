use std::time::Instant;

const DAY: u8 = 4;

fn char_checker(line: &str, n: usize) -> bool {
    let chunks: Vec<&[u8]> = line.as_bytes().chunks(n).collect();
    for i in 0..n {
        let mut to_match = chunks[0][i];

        for chunk in &chunks {
            if i >= chunk.len() {
                continue;
            }

            if chunk[i] == b'?' || chunk[i] == to_match || to_match == b'?' {
                if to_match == b'?' {
                    to_match = chunk[i];
                }

                continue;
            }

            return false;
        }
    }
    true
}

fn solve(input: &str) -> i64 {
    let fixed_input: String = input.lines().collect();

    let mut result = 0_i64;
    for line in fixed_input.lines() {
        for i in 1..=line.len() {
            let tmp = char_checker(line, i);
            if tmp {
                result += i as i64;
                break;
            }
        }
    }

    result
}

fn main() {
    let input = aoc_2026::read_input(DAY);
    let t = Instant::now();
    println!("Day {DAY} Part 2: {} ({:?})", solve(&input), t.elapsed());
}
