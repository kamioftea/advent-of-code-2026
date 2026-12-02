//! This is my solution for [Advent of Code - Day 1: _Dusty Shed_](https://adventofcode.com/2026/day/1)
//!
//! - [`parse_input`] converts the file contents to a list of numbers
//! - [`solutions`] returns a pair of the solutions to each part. It uses [`ids_by_count_desc`] to sort the ids by 
//!   commonality, then takes the product of the first three and last three to give the part one and part two 
//!   solutions respectively.

use itertools::Itertools;
use std::fs;

/// The entry point for running the solutions with the 'real' puzzle input.
///
/// - The puzzle input is expected to be at `<project_root>/res/day-1-input`
/// - It is expected this will be called by [`super::main()`] when the user elects to run day 1.
pub fn run() {
    let _contents = fs::read_to_string("res/day-1-input.txt").expect("Failed to read file");
    
    let ids = parse_input(&_contents);
    
    let (part_1, part_2) = solutions(&ids);
    
    println!("The product of the most frequent three ids is {}", part_1);
    println!("The product of the least frequent three ids is {}", part_2);
}

/// Parse the puzzle input as a list of numbers, one per line
fn parse_input(input: &String) -> Vec<usize> {
    input.lines()
        .flat_map(|id_str| id_str.parse())
        .collect()
}


/// Sorts the ids by their counts
fn ids_by_count_desc(ids: &Vec<usize>) -> Vec<usize> {
    ids.into_iter()
        .counts()
        .into_iter()
        .sorted_by(|(_, a), (_, b)| b.cmp(a))
        .map(|(&id, _)| id)
        .collect()
}

/// The solution to part one and part two use the same sorted list. So this uses [`ids_by_count_desc`] to do the 
/// sorting once, and then caclulates the solution to each part, returning them as a tuple: `(part_1, part_2)`.
fn solutions(ids: &Vec<usize>) -> (usize, usize) {
    let by_count = ids_by_count_desc(ids);
    (
        by_count.iter().take(3).product(),
        by_count.iter().rev().take(3).product()
    )
}

#[cfg(test)]
mod tests {
    use crate::day_1::*;
    use crate::helpers::test::assert_contains_in_any_order;

    fn sample_input() -> String {
        "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76"
            .to_string()
    }

    fn sample_ids() -> Vec<usize> {
        vec![
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ]
    }

    #[test]
    fn can_parse_input() {
        assert_eq!(parse_input(&sample_input()), sample_ids());
    }

    #[test]
    fn can_find_top_three_ids() {
        assert_contains_in_any_order(
            ids_by_count_desc(&sample_ids()).into_iter().take(3).collect::<Vec<usize>>(),
            vec![57, 43, 76]
        );
    }

    #[test]
    fn can_aggregate_ids() {
        assert_eq!(solutions(&sample_ids()), (186276, 193050));
    }
}
