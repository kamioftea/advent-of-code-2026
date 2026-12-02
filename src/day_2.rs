//! This is my solution for [Advent of Code - Day 2: _Fulminating Farmland_](https://adventofcode.com/2026/day/2)
//!
//!

use itertools::Itertools;
use std::fs;

/// The entry point for running the solutions with the 'real' puzzle input.
///
/// - The puzzle input is expected to be at `<project_root>/res/day-2-input`
/// - It is expected this will be called by [`super::main()`] when the user elects to run day 2.
pub fn run() {
    let _contents = fs::read_to_string("res/day-2-input.txt").expect("Failed to read file");

    println!(
        "The robot travels {} distance",
        calculate_distance_travelled(&_contents)
    );
    
    println!(
        "With the waypoints rearranged the robot could travel {}",
        calculate_furthest_distance_possible(&_contents)
    );
}

fn position(colour: &char) -> Option<usize> {
    match colour {
        'r' => Some(0),
        'o' => Some(1),
        'y' => Some(2),
        'g' => Some(3),
        'b' => Some(4),
        'v' => Some(5),
        _ => None,
    }
}

fn calculate_waypoint_distance(current: usize, next: char) -> usize {
    if let Some(pos) = position(&next) {
        if pos == current % 6 {
            6
        } else {
            // +6 is a no-op dur to modulo 6 maths, but keeps everything positive
            (6 + pos - current % 6) % 6
        }
    } else {
        0
    }
}

fn calculate_distance_travelled(waypoints: &String) -> usize {
    waypoints
        .chars()
        .fold(0, |pos, next| pos + calculate_waypoint_distance(pos, next))
}

fn calculate_furthest_distance_possible(waypoints: &String) -> usize {
    waypoints
        .chars()
        .sorted_by(|a, b| {
            calculate_waypoint_distance(0, *b).cmp(&calculate_waypoint_distance(0, *a))
        })
        .fold(0, |pos, next| pos + calculate_waypoint_distance(pos, next))
}

#[cfg(test)]
mod tests {
    use crate::day_2::*;

    #[test]
    fn can_calculate_distance() {
        assert_eq!(calculate_waypoint_distance(0, 'o'), 1);
        assert_eq!(calculate_waypoint_distance(1, 'b'), 3);
        assert_eq!(calculate_waypoint_distance(4, 'b'), 6);
        assert_eq!(calculate_waypoint_distance(10, 'v'), 1);
        assert_eq!(calculate_waypoint_distance(11, 'b'), 5);
    }

    #[test]
    fn can_calculate_distance_travelled() {
        assert_eq!(calculate_distance_travelled(&"obbvb".to_string()), 16);
        assert_eq!(calculate_distance_travelled(&"roygbv".to_string()), 11);
        assert_eq!(calculate_distance_travelled(&"vbgyor".to_string()), 30);
        assert_eq!(calculate_distance_travelled(&"vvvvvv".to_string()), 35);
    }

    #[test]
    fn can_calculate_furthest_distance_possible() {
        assert_eq!(
            calculate_furthest_distance_possible(&"rybryb".to_string()),
            32
        );
        assert_eq!(
            calculate_furthest_distance_possible(&"rvvvbg".to_string()),
            33
        );
        assert_eq!(
            calculate_furthest_distance_possible(&"groovyyoyo".to_string()),
            55
        );
        assert_eq!(
            calculate_furthest_distance_possible(&"roygbvroygbvroygbv".to_string()),
            103
        );
    }
}
