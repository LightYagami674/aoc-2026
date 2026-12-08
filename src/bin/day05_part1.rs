use std::{collections::HashSet, time::Instant};

use regex::Regex;

const DAY: u8 = 5;


#[derive(Debug, PartialEq)]
enum Button {
    Append(i64),
    Mul(i64),
    Div(i64),
    Replace(String, String),
    Oct,
    Bksp,
}

fn parse_buttons(input: &str) -> Vec<Button> {
    let re = Regex::new(
        r"\[(?:(?<from>\d+)->(?<to>\d+)|(?<op>[*/])(?<operand>\d+)|(?<append>\d+)|(?<cmd>oct|bksp))\]",
    )
    .unwrap();

    re.captures_iter(input)
        .map(|caps| {
            if let (Some(from), Some(to)) = (caps.name("from"), caps.name("to")) {
                Button::Replace(from.as_str().to_string(), to.as_str().to_string())
            } else if let (Some(op), Some(val)) = (caps.name("op"), caps.name("operand")) {
                let n = val.as_str().parse().unwrap();
                match op.as_str() {
                    "*" => Button::Mul(n),
                    "/" => Button::Div(n),
                    _ => unreachable!(),
                }
            } else if let Some(val) = caps.name("append") {
                Button::Append(val.as_str().parse().unwrap())
            } else if let Some(cmd) = caps.name("cmd") {
                match cmd.as_str() {
                    "oct" => Button::Oct,
                    "bksp" => Button::Bksp,
                    _ => unreachable!(),
                }
            } else {
                unreachable!()
            }
        })
        .collect()
}

fn calc(result_set: &mut HashSet<i64>, buttons: &   Vec<Button>, cur_val: i64, use_count: i64) {
    if use_count > 3 {
        return;
    }

    if use_count == 3 {
        result_set.insert(cur_val);
        return;
    }

    for button in buttons {
        let new_val: i64 = match button {
            Button::Append(n) => format!("{cur_val}{n}").parse().unwrap(),
            Button::Bksp => {
                cur_val/10
            },
            Button::Div(n) => {
                cur_val/n
            },
            Button::Mul(n) => {
                cur_val*n
            },
            Button::Replace(a,b) => {
                cur_val.to_string().replace(a.as_str(), b.as_str()).parse().unwrap()
            },
            Button::Oct => format!("{cur_val:o}").parse().unwrap(),
        };

        calc(result_set, buttons, new_val, use_count + 1);
    }
}


fn solve(input: &str) -> i64 {
    let buttons = parse_buttons(input);

    let mut result_set: HashSet<i64> = HashSet::new();
    result_set.insert(0);

    calc(&mut result_set, &buttons, 0, 0);

    let mut result = 0_i64;

    for num in result_set {
        result += num;
    }

    result
}

fn main() {
    let input = aoc_2026::read_input(DAY);
    let t = Instant::now();
    println!("Day {DAY} Part 1: {} ({:?})", solve(&input), t.elapsed());
}
