/*
 * ElfScript Brigade
 *
 * Advent Of Code 2026 Day 06
 * Rust Solution
 *
 * Day 6: Obscured Airfield
 *
 * https://adventofcode.com/2026/day/6
 *
 */

use esb_fireplace::{FireplaceError, FireplaceResult};

use std::{
    collections::{HashMap, HashSet},
    fmt::Display,
};

type Grid = HashMap<u32, HashSet<u32>>;

fn parse(s: &str) -> Grid {
    let mut grid = HashMap::new();
    for line in s.lines() {
        let mut t = line.split("-");
        let from: u32 = t.next().unwrap().parse().unwrap();
        let to: HashSet<u32> = t
            .next()
            .unwrap()
            .split(",")
            .map(|s| s.parse().unwrap())
            .collect();
        grid.entry(from)
            .and_modify(|s: &mut HashSet<u32>| {
                for e in to.iter() {
                    s.insert(*e);
                }
            })
            .or_insert(to.clone());
        for e in to.iter() {
            grid.entry(*e).or_insert(HashSet::new()).insert(from);
        }
    }

    grid
}

fn solve_pt1(input_data: &str, _args: Vec<String>) -> FireplaceResult<impl Display> {
    let mut grid = parse(input_data);
    // println!("{:?}", grid);
    while grid.len() > 1 {
        let mut removed: Vec<u32> = Vec::new();
        grid.retain(|k, v| {
            if !(v.len() >= 4) {
                removed.push(*k);
            };
            v.len() >= 4
        });
        // println!("{:?}", removed);
        for (k, mut v) in grid.iter_mut() {
            v.retain(|e| !removed.contains(e));
        }
        // println!("{}", grid.len());
        // println!("{:?}", grid);
    }
    Ok(*grid.iter().next().unwrap().0)
}

fn remove(grid: &mut Grid, key: u32) {
    grid.remove(&key);
    for (_, v) in grid.iter_mut() {
        v.retain(|e| !(*e == key));
    }
}

fn solve_pt2(input_data: &str, _args: Vec<String>) -> FireplaceResult<impl Display> {
    let mut nodes = parse(input_data);
    // println!("elements: {}", grid.len());
    let size = (nodes.len() as f64).sqrt() as usize;
    // println!("{}", size);

    // [y][x]
    let mut grid: Vec<Vec<u32>> = vec![vec![0; size]; size];
    let mut added = HashSet::new();

    // initialize first element
    let first_corner = *nodes.iter().find(|e| e.1.len() <= 2).unwrap().0;
    println!("first corner: {}", first_corner);
    grid[0][0] = first_corner;
    added.insert(first_corner);

    // initialize first row
    for x in 1..grid.len() {
        let id = nodes
            .iter()
            .find(|e| e.1.len() <= 3 && e.1.contains(&grid[0][x - 1]) && !added.contains(e.0))
            .unwrap()
            .0;
        grid[0][x] = *id;
        added.insert(*id);
    }
    // println!("{:?}", grid);

    // rest
    for y in 1..grid.len() {
        // first element
        let id = nodes
            .iter()
            .find(|e| e.1.len() <= 3 && e.1.contains(&grid[y - 1][0]) && !added.contains(e.0))
            .unwrap()
            .0;
        grid[y][0] = *id;
        added.insert(*id);

        // rest
        for x in 1..grid[y].len() {
            let id = nodes
                .iter()
                .find(|e| {
                    e.1.contains(&grid[y - 1][x])
                        && e.1.contains(&grid[y][x - 1])
                        && !added.contains(e.0)
                })
                .unwrap_or_else(|| panic!("unable to find id for position {x} {y}:\n{:?}", grid))
                .0;
            grid[y][x] = *id;
            added.insert(*id);
        }
    }
    // println!("{:?}", grid);
    println!("size: {size}");
    let coordinates_1: (i32, i32) = grid
        .iter()
        .enumerate()
        .find_map(|(y, row)| {
            row.iter()
                .position(|&val| val == 1)
                .map(|x| (x as i32, y as i32))
        })
        .unwrap();
    println!(
        "coordinates id 1: {coordinates_1:?} / ({}, {})",
        (size as i32 - coordinates_1.0),
        (size as i32 - coordinates_1.1)
    );
    let coordinates_2: (i32, i32) = grid
        .iter()
        .enumerate()
        .find_map(|(y, row)| {
            row.iter()
                .position(|&val| val == 2)
                .map(|x| (x as i32, y as i32))
        })
        .unwrap();
    println!("coordinates id 2: {coordinates_2:?}",);
    let coordinates_3: (i32, i32) = grid
        .iter()
        .enumerate()
        .find_map(|(y, row)| {
            row.iter()
                .position(|&val| val == 3)
                .map(|x| (x as i32, y as i32))
        })
        .unwrap();
    println!("coordinates id 3: {coordinates_3:?}",);
    let coordinates_2026: (i32, i32) = grid
        .iter()
        .enumerate()
        .find_map(|(y, row)| {
            row.iter()
                .position(|&val| val == 2026)
                .map(|x| (x as i32, y as i32))
        })
        .unwrap();
    println!("coordinates id 2026: {coordinates_2026:?}",);
    let d_1_2 = (
        coordinates_2.0 as i32 - coordinates_1.0 as i32,
        coordinates_2.1 as i32 - coordinates_1.1 as i32,
    );
    let d_2_3 = (
        coordinates_3.0 as i32 - coordinates_2.0 as i32,
        coordinates_3.1 as i32 - coordinates_2.1 as i32,
    );
    let d_3_1 = (
        coordinates_1.0 as i32 - coordinates_3.0 as i32,
        coordinates_1.1 as i32 - coordinates_3.1 as i32,
    );
    println!("{d_1_2:?}, {d_2_3:?}, {d_3_1:?}");
    // (x, y)
    let expected_1 = (47, 30);
    let expected_2 = (29, 59);
    let expected_3 = (56, 35);
    let ed_1_2 = (expected_2.0 - expected_1.0, expected_2.1 - expected_1.1);
    let ed_2_3 = (expected_3.0 - expected_2.0, expected_3.1 - expected_2.1);
    let ed_3_1 = (expected_1.0 - expected_3.0, expected_1.1 - expected_3.1);
    println!("{ed_1_2:?}, {ed_2_3:?}, {ed_3_1:?}");
    let swap = d_1_2.0.abs() == (ed_1_2.1 as i32).abs();
    let flip_x = d_1_2.0 == -ed_1_2.0;
    let flip_y = d_1_2.1 == -ed_1_2.1;
    println!("swap: {swap}, flip x: {flip_x}, flip y: {flip_y}");

    let mut coordinates = [
        coordinates_1,
        coordinates_2,
        coordinates_3,
        coordinates_2026,
    ];
    if swap {
        coordinates.iter_mut().for_each(|t| *t = (t.1, t.0))
    }
    if flip_x {
        coordinates.iter_mut().for_each(|t| t.0 = -t.0)
    }
    if flip_y {
        coordinates.iter_mut().for_each(|t| t.1 = -t.1)
    }
    println!("{:?}", coordinates);
    let offset_x = coordinates[0].0 - expected_1.0;
    let offset_y = coordinates[0].1 - expected_1.1;
    println!("offset: {offset_x}, {offset_y}");
    coordinates.iter_mut().for_each(|t| {
        t.0 -= offset_x;
        t.1 -= offset_y
    });
    println!("{:?}", coordinates);
    // i don't know how it work, but it works sometimes. output is correct if the other coordinates of the output are also correct
    Ok(0)
}

fn main() -> Result<(), FireplaceError> {
    // 🎅🎄❄️☃️🎁🦌
    // Bright christmas lights HERE
    esb_fireplace::v1_run(solve_pt1, solve_pt2)?;
    Ok(())
}
