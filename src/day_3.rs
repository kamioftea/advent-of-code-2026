//! This is my solution for [Advent of Code - Day 3: _Foggy Forest_](https://adventofcode.com/2026/day/3)
//!
//!

use itertools::Itertools;
use std::fs;

#[derive(Eq, PartialEq, Debug)]
struct Forest {
    trees: Vec<Vec<usize>>,
    width: usize,
    height: usize,
}

impl From<&String> for Forest {
    fn from(value: &String) -> Self {
        let trees = value
            .lines()
            .map(|line| {
                line.chars()
                    .enumerate()
                    .filter(|&(_, char)| char == '#')
                    .map(|(idx, _)| idx)
                    .collect()
            })
            .collect();

        Forest {
            trees,
            width: value.lines().next().unwrap_or("").len(),
            height: value.lines().count(),
        }
    }
}

impl Forest {
    fn count_squares(&self) -> usize {
        self.trees
            .iter()
            .enumerate()
            .map(|(idx, row)| {
                let mut row_count = 0;
                for [a, b] in row.iter().array_combinations() {
                    let spacing = b - a;

                    if let Some(square_row) = self.trees.get(idx + spacing)
                        && square_row.contains(a)
                        && square_row.contains(b)
                    {
                        row_count += 1;
                    }
                }

                row_count
            })
            .sum()
    }
}

/// The entry point for running the solutions with the 'real' puzzle input.
///
/// - The puzzle input is expected to be at `<project_root>/res/day-3-input`
/// - It is expected this will be called by [`super::main()`] when the user elects to run day 3.
pub fn run() {
    let contents = fs::read_to_string("res/day-3-input.txt").expect("Failed to read file");

    let forest = Forest::from(&contents);

    println!(
        "There are {} squares formed by trees",
        forest.count_squares()
    )
}

#[cfg(test)]
mod tests {
    use crate::day_3::*;

    fn one_square_inputs() -> Vec<String> {
        vec![
            "\
#...#
.....
.....
.....
#...#"
                .to_string(),
            "\
.#..#
.....
.....
.#..#
....."
                .to_string(),
            "\
.....
.....
.##..
.##..
....."
                .to_string(),
            "\
#.###
.##.#
##.##
.#.#.
.##.#"
                .to_string(),
        ]
    }

    #[test]
    fn can_parse_input() {
        let input = "\
#...#
.....
.....
.....
#...#"
            .to_string();

        let forest = Forest::from(&input);
        assert_eq!(forest.width, 5);
        assert_eq!(forest.height, 5);
        assert_eq!(forest.trees.len(), 5);

        assert_eq!(forest.trees.get(0), Some(&vec![0, 4].into_iter().collect()));
        for i in 1..=3 {
            assert_eq!(forest.trees.get(i), Some(&vec![].into_iter().collect()))
        }
        assert_eq!(forest.trees.get(4), Some(&vec![0, 4].into_iter().collect()));
    }

    #[test]
    fn can_count_squares() {
        for input in one_square_inputs() {
            assert_eq!(Forest::from(&input).count_squares(), 1)
        }

        let grid = Forest::from(
            &"\
#.#.#
.....
#.#.#
.....
#.#.#"
                .to_string(),
        );

        assert_eq!(grid.count_squares(), 5);

        let full = Forest::from(
            &"\
#####
#####
#####
#####
#####"
                .to_string(),
        );

        assert_eq!(full.count_squares(), 30);
    }
}
