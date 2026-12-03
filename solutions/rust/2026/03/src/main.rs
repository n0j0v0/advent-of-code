/*
 * ElfScript Brigade
 *
 * Advent Of Code 2026 Day 03
 * Rust Solution
 *
 * Day 3: Foggy Forest
 *
 * https://adventofcode.com/2026/day/3
 *
 */

use esb_fireplace::{FireplaceError, FireplaceResult};

use std::fmt::Display;

// vec[row][col]
fn parse(s: &str) -> Vec<Vec<bool>> {
    let mut o = Vec::new();
    for line in s.lines() {
        o.push(
            line.trim()
                .chars()
                .map(|c| match c {
                    '#' => true,
                    '.' => false,
                    _ => panic!("Unknown char"),
                })
                .collect(),
        );
    }
    o
}

fn distance_to_next_in_row(row: &[bool], col: usize) -> Vec<usize> {
    // row[col + 1..].iter().position(|e| *e).map(|i| i + 1)
    row[col + 1..]
        .iter()
        .enumerate()
        .filter(|(_, b)| **b)
        .map(|(i, _)| i + 1)
        .collect()
}

fn check(grid: &[Vec<bool>], row: i32, col: i32) -> bool {
    if row < 0 || col < 0 {
        return false;
    }
    if let Some(row) = grid.get(row as usize) {
        if let Some(tree) = row.get(col as usize) {
            return *tree;
        }
    }
    false
}

fn solve_pt1(input_data: &str, _args: Vec<String>) -> FireplaceResult<impl Display> {
    let grid = parse(input_data);
    let mut count = 0;
    for (y, row) in grid.iter().enumerate() {
        for (x, tree) in row.iter().enumerate() {
            if *tree {
                for length in distance_to_next_in_row(row, x) {
                    if check(&grid, (y + length) as i32, x as i32)
                        && check(&grid, (y + length) as i32, (x + length) as i32)
                    {
                        count += 1;
                    }
                }
            }
        }
    }
    Ok(count)
}

// returns (y, x) as relative coordinates
// note that in return always x >= 1
fn find_all_possible_corners(grid: &[Vec<bool>], y: usize, x: usize) -> Vec<(usize, usize)> {
    let mut o = Vec::new();
    for (yi, row) in grid[y..].iter().enumerate() {
        for (xi, tree) in row[x + 1..].iter().enumerate() {
            if *tree {
                o.push((yi, xi + 1));
            };
        }
    }
    o
}

fn solve_pt2(input_data: &str, _args: Vec<String>) -> FireplaceResult<impl Display> {
    let grid = parse(input_data);
    let mut count = 0;
    for (y, row) in grid.iter().enumerate() {
        for (x, tree) in row.iter().enumerate() {
            if *tree {
                // println!("x, y: {x}, {y}");
                for (corner_y, corner_x) in find_all_possible_corners(&grid, y, x) {
                    // println!("    corner: {corner_x}, {corner_y}");
                    let distance_x = corner_x as i32;
                    let distance_y = corner_y as i32;
                    // println!("    dx: {distance_x}, dy: {distance_y}");
                    if check(&grid, y as i32 + distance_x, x as i32 - distance_y)
                        && check(
                            &grid,
                            y as i32 + corner_y as i32 + distance_x,
                            x as i32 + corner_x as i32 - distance_y,
                        )
                    {
                        count += 1;
                    }
                }
            }
        }
    }
    Ok(count)
}

fn main() -> Result<(), FireplaceError> {
    // 🎅🎄❄️☃️🎁🦌
    // Bright christmas lights HERE
    esb_fireplace::v1_run(solve_pt1, solve_pt2)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn test_find_next_in_row2() {
        assert_eq!(
            distance_to_next_in_row(&[false, true, false, true, true], 1),
            vec![2, 3]
        )
    }
    #[test]
    fn test_find_next_in_row() {
        assert_eq!(
            distance_to_next_in_row(&[false, true, false, false, true], 1),
            vec![3]
        )
    }

    #[test]
    fn test_check() {
        assert!(check(&[vec![true, false]], 0, 0))
    }
    #[test]
    fn test_check2() {
        assert!(!check(&[vec![true, false]], 1, 0))
    }

    #[test]
    fn test_find_all_possible_corners() {
        assert_eq!(
            find_all_possible_corners(
                &[
                    vec![true, false, true],
                    vec![false, false, true],
                    vec![true, true, false]
                ],
                0,
                0
            ),
            vec![(0, 2), (1, 2), (2, 1)]
        )
    }
}
