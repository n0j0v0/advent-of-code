/*
 * ElfScript Brigade
 *
 * Advent Of Code 2026 Day 04
 * Rust Solution
 *
 * Day 4: Perilous Pier
 *
 * https://adventofcode.com/2026/day/4
 *
 */

use esb_fireplace::{FireplaceError, FireplaceResult};

use std::fmt::Display;

fn parse(s: &str) -> Vec<String> {
    let mut o = Vec::new();
    for line in s.lines() {
        o.push(line.to_owned());
    }
    o
}

const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn enumerations(b: &str) -> Vec<String> {
    if b.len() == 1 {
        if b.starts_with('?') {
            return COLORS.iter().map(|c| c.to_string()).collect();
        } else {
            return vec![b.chars().next().unwrap().to_string()];
        }
    }
    enumerations(&b[0..1])
        .iter()
        .flat_map(|e| {
            enumerations(&b[1..])
                .iter()
                .map(|e2| format!("{}{}", e, e2))
                .collect::<Vec<String>>()
        })
        .collect()
}

fn check_sequence(barcode: &str, sequence: &str) -> bool {
    let mut sequence_iter = sequence.chars().cycle();
    for c in barcode.chars() {
        if c == '?' {
            sequence_iter.next();
        } else {
            if sequence_iter.next().unwrap() != c {
                return false;
            }
        }
    }
    true
}

fn find_instructions(b: &str) -> i32 {
    for i in 1..b.len() {
        // println!("    {:?}", enumerations(&b[0..i]));
        for e in enumerations(&b[0..i]) {
            if check_sequence(b, &e) {
                return e.len() as i32;
            }
        }
    }
    b.len() as i32
}

fn solve_pt1(input_data: &str, _args: Vec<String>) -> FireplaceResult<impl Display> {
    let codes = parse(input_data);
    let mut instructions = 0;
    for code in codes {
        // println!("code: {code}");
        instructions += find_instructions(&code);
    }
    Ok(instructions)
}

fn parse_pt2(s: &str) -> String {
    let mut o = String::new();
    for line in s.lines() {
        o.push_str(line);
    }
    o
}

fn check(b: &str, position: usize, spacing: usize) -> bool {
    assert!(position < spacing);
    assert!(position < b.len());
    let first_char = b.chars().nth(position).unwrap();
    let mut possible = if first_char == '?' {
        None
    } else {
        Some(first_char)
    };
    for e in b.chars().skip(position).step_by(spacing) {
        if e != '?' {
            if let Some(possible) = possible {
                if possible != e {
                    return false;
                }
            } else {
                if e != '?' {
                    possible = Some(e)
                }
            }
        }
    }
    true
}

fn solve_pt2(input_data: &str, _args: Vec<String>) -> FireplaceResult<impl Display> {
    let b = parse_pt2(input_data);
    // println!("{}", b);
    'outer: for spacing in 1..b.len() - 1 {
        for position in 0..spacing {
            if !check(&b, position, spacing) {
                continue 'outer;
            }
        }
        return Ok(spacing);
    }
    Ok(b.len())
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
    fn test_enumerations() {
        assert_eq!(enumerations("?b"), vec!["rb", "ob", "yb", "gb", "bb", "vb"])
    }

    #[test]
    fn test_enumerations2() {
        assert_eq!(enumerations("r?"), vec!["rr", "ro", "ry", "rg", "rb", "rv"])
    }

    #[test]
    fn test_check_sequence1() {
        assert_eq!(check_sequence("bb", "b"), true)
    }
    #[test]
    fn test_check_sequence2() {
        assert_eq!(check_sequence("br", "br"), true)
    }
    #[test]
    fn test_check_sequence3() {
        assert_eq!(check_sequence("brb", "br"), true)
    }
    #[test]
    fn test_check_sequence4() {
        assert_eq!(check_sequence("brr", "br"), false)
    }
    #[test]
    fn test_check_sequence5() {
        assert_eq!(check_sequence("?rv", "vr"), true)
    }

    #[test]
    fn test_get_possible1() {
        assert_eq!(check("?rv", 0, 1), false)
    }
    #[test]
    fn test_get_possible2() {
        assert_eq!(check("?r?", 0, 1), true)
    }
    #[test]
    fn test_get_possible3() {
        assert_eq!(check("?r??vr", 1, 2), true)
    }
    #[test]
    fn test_get_possible4() {
        assert_eq!(check("?r?vvr", 1, 2), false)
    }
    #[test]
    fn test_get_possible5() {
        assert_eq!(check("?r?", 0, 2), true)
    }
}
