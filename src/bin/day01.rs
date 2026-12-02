use std::time::Instant;

const DAY: u8 = 1;

fn part1(_input: &str) -> i64 {
    todo!()
}

fn part2(_input: &str) -> i64 {
    todo!()
}

fn main() {
    let input = aoc_2026::read_input(DAY);

    let t1 = Instant::now();
    println!("Part 1: {} ({:?})", part1(&input), t1.elapsed());

    let t2 = Instant::now();
    println!("Part 2: {} ({:?})", part2(&input), t2.elapsed());
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 0);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
