//! This is my solution for [Advent of Code - Day 3: _Foggy Forest_](https://adventofcode.com/2026/day/3)
//!
//! The solution is encapsulated in the [`Forest`] `struct`.
//!
//! - [`Forest::from`] parses the puzzle input into a set of [`Tree`]s.
//! - [`Forest::count_squares`] solves both parts taking a flag to indicate whether part 2's rotated squares should
//!   be included in the count.

use itertools::Itertools;
use std::collections::HashSet;
use std::fs;

/// Holds the coordinates of a tree as (x, y)
type Tree = (isize, isize);

/// Represents a forest of trees as a `HashSet` of their coordinates
#[derive(Eq, PartialEq, Debug)]
struct Forest {
    trees: HashSet<Tree>,
}

impl From<&String> for Forest {
    /// Parses the puzzle input as a [`Forest`]. Expects the grid to be laid out as ascii art, with each tree being
    /// represented by a `#`.
    fn from(value: &String) -> Self {
        let trees = value
            .lines()
            .enumerate()
            .flat_map(|(y, line)| {
                line.chars()
                    .enumerate()
                    .filter(|&(_, char)| char == '#')
                    .map(move |(x, _)| (x as isize, y as isize))
            })
            .collect();

        Forest { trees }
    }
}

impl Forest {
    /// The solution to parts 1 and 2, `include_rotations` should be `true` for part 2.
    ///
    /// It takes each pair of trees,
    /// - extrudes the two squares that they could be the side of,
    /// - filters the squares to those that have trees at all four corners
    /// - normalises the squares by sorting the vertices
    /// - counts the unique squares
    fn count_squares(&self, include_rotations: bool) -> usize {
        self.trees
            .iter()
            .array_combinations()
            .filter(|[(x1, _), (x2, _)]| include_rotations || x1 == x2)
            .flat_map(|[&(x1, y1), &(x2, y2)]| {
                let dx = x2 - x1;
                let dy = y2 - y1;

                [
                    [(x1, y1), (x2, y2), (x1 - dy, y1 + dx), (x2 - dy, y2 + dx)],
                    [(x1, y1), (x2, y2), (x1 + dy, y1 - dx), (x2 + dy, y2 - dx)],
                ]
            })
            .filter(|square| square.iter().all(|tree| self.trees.contains(tree)))
            .map(|mut square| {
                square.sort_unstable();
                square
            })
            .unique()
            .count()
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
        forest.count_squares(false)
    );

    println!(
        "There are {} squares formed by trees",
        forest.count_squares(true)
    );
}

#[cfg(test)]
mod tests {
    use crate::day_3::*;
    use crate::helpers::test::assert_contains_in_any_order;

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
        assert_eq!(forest.trees.len(), 4);
        assert_contains_in_any_order(forest.trees, vec![(0, 0), (0, 4), (4, 0), (4, 4)])
    }

    #[test]
    fn can_count_squares() {
        for input in one_square_inputs() {
            assert_eq!(Forest::from(&input).count_squares(false), 1)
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

        assert_eq!(grid.count_squares(false), 5);

        let full = Forest::from(
            &"\
#####
#####
#####
#####
#####"
                .to_string(),
        );

        assert_eq!(full.count_squares(false), 30);
    }

    #[test]
    fn can_count_rotated_squares() {
        let rotated_clockwise = Forest::from(
            &"\
.#...
....#
.....
#....
...#."
                .to_string(),
        );

        assert_eq!(rotated_clockwise.count_squares(true), 1);

        let rotated_anticlockwise = Forest::from(
            &"\
...#.
#....
.....
....#
.#..."
                .to_string(),
        );

        assert_eq!(rotated_anticlockwise.count_squares(true), 1);

        let grid = Forest::from(
            &"\
#.#.#
.....
#.#.#
.....
#.#.#"
                .to_string(),
        );

        assert_eq!(grid.count_squares(true), 6);

        let scatter = Forest::from(
            &"\
#.###
.##.#
##.##
.#.#.
.##.#"
                .to_string(),
        );

        assert_eq!(scatter.count_squares(true), 5);

        let full = Forest::from(
            &"\
#######
#######
#######
#######
#######
#######
#######"
                .to_string(),
        );

        assert_eq!(full.count_squares(true), 196);
    }
}
