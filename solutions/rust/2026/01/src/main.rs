/*
 * ElfScript Brigade
 *
 * Advent Of Code 2026 Day 01
 * Rust Solution
 *
 * Day 1: Dusty Shed
 *
 * https://adventofcode.com/2026/day/1
 *
 */

use esb_fireplace::{FireplaceError, FireplaceResult};

use std::{collections::HashMap, fmt::Display};

fn parse(s: &str) -> Vec<u32> {
    s.lines().map(|s| s.parse().unwrap()).collect()
}

fn solve_pt1(input_data: &str, _args: Vec<String>) -> FireplaceResult<impl Display> {
    let v = parse(input_data);
    let mut count = HashMap::new();
    for e in v {
        count.entry(e).and_modify(|e| *e += 1).or_insert(1);
    }
    let mut count: Vec<(&u32, &i32)> = count.iter().collect();
    count.sort_by_key(|e| e.1);
    count.reverse();
    Ok(count[0..3].iter().map(|e| e.0).product::<u32>())
}

fn solve_pt2(input_data: &str, _args: Vec<String>) -> FireplaceResult<impl Display> {
    let v = parse(input_data);
    let mut count = HashMap::new();
    for e in v {
        count.entry(e).and_modify(|e| *e += 1).or_insert(1);
    }
    let mut count: Vec<(&u32, &i32)> = count.iter().collect();
    count.sort_by_key(|e| e.1);
    Ok(count[0..3].iter().map(|e| e.0).product::<u32>())
}

fn main() -> Result<(), FireplaceError> {
    // 🎅🎄❄️☃️🎁🦌
    // Bright christmas lights HERE
    esb_fireplace::v1_run(solve_pt1, solve_pt2)?;
    Ok(())
}
