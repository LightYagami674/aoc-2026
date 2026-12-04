use std::{collections::HashSet, time::Instant};

const DAY: u8 = 3;

fn solve(_input: &str) -> i64 {
    let grid: Vec<Vec<char>> = _input.lines().
    map(|s| s.chars().collect())
    .collect();

    let m = grid.len();
    let n = grid[0].len();

    let mut trees_set: HashSet<(i64, i64)> = HashSet::new();
    let mut trees: Vec<(usize,usize)> = Vec::new();

    for i in 0..m {
        for j in 0..n {
            if grid[i][j] == '#' {
                trees.push((i,j));
                trees_set.insert((i as i64,j as i64));
            }
        }
    }

    let mut result = 0_i64;

    let tree_len = trees.len();

    for i in 0..tree_len {
        for j in i+1..tree_len {
            let dx = trees[j].0 as i64 - trees[i].0 as i64;
            let dy = trees[j].1 as i64 - trees[i].1 as i64;

            if dy <= 0 || dx < 0 {
                continue;
            }

            let edge1 = &(trees[i].0 as i64 + dy, trees[i].1 as i64 - dx);
            let edge2 = &(trees[j].0 as i64 + dy, trees[j].1 as i64 - dx);

            
            if trees_set.contains(edge1) && trees_set.contains(edge2) {
                result += 1;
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
