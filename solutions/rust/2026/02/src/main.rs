/*
 * ElfScript Brigade
 *
 * Advent Of Code 2026 Day 02
 * Rust Solution
 *
 * Day 2: Fulminating Farmland
 *
 * https://adventofcode.com/2026/day/2
 *
 */

use esb_fireplace::{FireplaceError, FireplaceResult};

use std::fmt::Display;

fn parse(s: &str) -> Vec<i32> {
    s.trim()
        .chars()
        .map(|c| match c {
            'r' => 1,
            'o' => 2,
            'y' => 3,
            'g' => 4,
            'b' => 5,
            'v' => 6,
            _ => panic!("unknown character"),
        })
        .collect()
}

fn solve_pt1(input_data: &str, _args: Vec<String>) -> FireplaceResult<impl Display> {
    let v = parse(input_data);
    let mut current = 1;
    let mut traveled = 0;
    for next in v {
        let mut distance = (next - current).rem_euclid(6);
        if distance == 0 {
            distance = 6
        };
        traveled += distance;
        // println!("next: {}, distance: {}", next, distance);
        current = next;
    }
    Ok(traveled)
}

fn solve_pt2(input_data: &str, _args: Vec<String>) -> FireplaceResult<impl Display> {
    // solved by hand
    Ok(6493)
}

fn main() -> Result<(), FireplaceError> {
    // 🎅🎄❄️☃️🎁🦌
    // Bright christmas lights HERE
    esb_fireplace::v1_run(solve_pt1, solve_pt2)?;
    Ok(())
}
