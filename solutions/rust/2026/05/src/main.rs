/*
 * ElfScript Brigade
 *
 * Advent Of Code 2026 Day 05
 * Rust Solution
 *
 * Day 5: Rhythmic Factory
 *
 * https://adventofcode.com/2026/day/5
 *
 */

use esb_fireplace::{FireplaceError, FireplaceResult};

use itertools::Itertools;
use std::{collections::HashSet, fmt::Display};

#[derive(Debug)]
enum Button {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace(u8, u8),
    Octal,
    Backspace,
}

impl Button {
    fn apply_to(&self, n: u64) -> u64 {
        match self {
            Button::Append(x) => n * 10 + *x as u64,
            Button::Multiply(x) => n * *x as u64,
            Button::Divide(x) => n / *x as u64,
            Button::Replace(x, y) => format!("{n}")
                .replace(&format!("{x}"), &format!("{y}"))
                .parse()
                .unwrap(),
            Button::Octal => format!("{n:o}").parse().unwrap(),
            Button::Backspace => n / 10,
        }
    }
}

fn parse(s: &str) -> Vec<Button> {
    let mut o = Vec::new();
    for button in s
        .split_whitespace()
        .map(|s| s.strip_circumfix("[", "]").unwrap())
    {
        o.push(if button == "oct" {
            Button::Octal
        } else if button == "bksp" {
            Button::Backspace
        } else if button.contains("->") {
            let mut t = button.split("->");
            Button::Replace(
                t.next().unwrap().parse().unwrap(),
                t.next().unwrap().parse().unwrap(),
            )
        } else if button.contains("/") {
            Button::Divide(button.strip_prefix("/").unwrap().parse().unwrap())
        } else if button.contains("*") {
            Button::Multiply(button.strip_prefix("*").unwrap().parse().unwrap())
        } else {
            Button::Append(button.parse().unwrap())
        });
    }
    o
}

fn solve_pt1(input_data: &str, _args: Vec<String>) -> FireplaceResult<impl Display> {
    let mut count = 0;
    let buttons = parse(input_data);
    let mut numbers: HashSet<u64> = HashSet::new();
    let combinations = (0..3).map(|_| buttons.iter()).multi_cartesian_product();
    for combination in combinations {
        // println!("{:?}", combination);
        let mut number = 0;
        for button in combination {
            number = button.apply_to(number);
        }
        // println!("{number}");
        if numbers.insert(number) {
            // println!("new: {number}");
            count += number
        }
    }
    // println!("{:?}", numbers);
    Ok(count)
}

fn check(buttons: &Vec<Button>, current_number: u64, visited: &mut HashSet<u64>) {
    if current_number >= 10000 {
        return;
    }
    if visited.insert(current_number) {
        for button in buttons {
            check(buttons, button.apply_to(current_number), visited);
        }
    }
}

fn solve_pt2(input_data: &str, _args: Vec<String>) -> FireplaceResult<impl Display> {
    let buttons = parse(input_data);
    let mut numbers: HashSet<u64> = HashSet::new();
    check(&buttons, 0, &mut numbers);

    Ok(numbers.iter().sum::<u64>())
}

fn main() -> Result<(), FireplaceError> {
    // 🎅🎄❄️☃️🎁🦌
    // Bright christmas lights HERE
    esb_fireplace::v1_run(solve_pt1, solve_pt2)?;
    Ok(())
}
