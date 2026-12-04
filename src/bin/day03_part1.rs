use std::{collections::{HashMap, HashSet}, time::Instant};

const DAY: u8 = 3;

fn solve(_input: &str) -> i64 {
    let grid: Vec<Vec<char>> = _input.lines().
    map(|s| s.chars().collect())
    .collect();

    let m = grid.len();
    let n = grid[0].len();

    let mut trees_set: HashSet<(usize, usize)> = HashSet::new();
    let mut trees: Vec<(usize,usize)> = Vec::new();

    for i in 0..m {
        for j in 0..n {
            if grid[i][j] == '#' {
                trees.push((i,j));
                trees_set.insert((i,j));
            }
        }
    }

    let mut result = 0_i64;

    let tree_len = trees.len();

    for i in 0..tree_len {
        for j in i+1..tree_len {
            if trees[i].0 != trees[j].0 {
                continue;
            }

            let square_len = trees[j].1 - trees[i].1;
            let edge1 = &(trees[i].0+square_len, trees[i].1);
            let edge2 = &(trees[i].0+square_len, trees[j].1);

            if trees_set.contains(edge1) && trees_set.contains(edge2) {
                result += 1 ;
            }
        }
    }


    result

}

fn main() {
    let input = aoc_2026::read_input(DAY);
    let t = Instant::now();
    println!("Day {DAY} Part 1: {} ({:?})", solve(&input), t.elapsed());
}
