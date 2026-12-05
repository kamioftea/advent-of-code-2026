//! This is my solution for [Advent of Code - Day 4: _Perilous Pier_](https://adventofcode.com/2026/day/4)
//!
//! The solution is built up from the following:
//!
//! - [`is_valid`] takes a barcode and a length for the repeating chunk, and validates if a repeating pattern of that
//!   length will product the full barcode.
//! - [`instruction_length`] Repeatedly tries [`is_valid`] for increasing lengths until it gets a match (or reaches
//!   the string length which is guaranteed to be valid.
//! - [`sum_instruction_lengths`] solves part one by mapping each line with [`instruction_length`]  and summing the
//!   results
//! - [`instruction_length_as_combined_barcode`] solves part two by calling [`instruction_length`] on the joined lines

use itertools::Itertools;
use std::fs;

/// The entry point for running the solutions with the 'real' puzzle input.
///
/// - The puzzle input is expected to be at `<project_root>/res/day-4-input`
/// - It is expected this will be called by [`super::main()`] when the user elects to run day 4.
pub fn run() {
    let contents = fs::read_to_string("res/day-4-input.txt").expect("Failed to read file");

    println!(
        "The sum of shortest instructions is {}",
        sum_instruction_lengths(&contents)
    );
    println!(
        "The shortest instruction for the combined barcode is {}",
        instruction_length_as_combined_barcode(&contents)
    );
}

/// Calculates if a repeated chunk of length `repetition_length` can produce the whole barcode
fn is_valid(barcode: &str, repetition_length: usize) -> bool {
    let mut expected_chunk: Vec<char> = "?".repeat(repetition_length).chars().collect();

    for chunk in &barcode.chars().chunks(repetition_length) {
        for (idx, char) in chunk.enumerate() {
            if char == '?' {
                continue
            }
            
            if expected_chunk[idx] == '?' {
                expected_chunk[idx] = char;
            } else if expected_chunk[idx] != char {
                return false;
            }
        }
    }

    true
}

/// Finds the shortest length of string that can be repeated to product the barcode by repeatedly calling
/// [`is_valid`] with increasing chuck sizes. The full barcode can be repeated once to match the barcode, so we can
/// return that as a fallback if a shorter chunk size isn't valid.
fn instruction_length(barcode: &str) -> usize {
    for len in 1..barcode.len() {
        if is_valid(barcode, len) {
            return len;
        }
    }

    barcode.len()
}

/// Part 1 - Treat each line as a separate barcode and sum the minimum chunk sizes for each
fn sum_instruction_lengths(barcodes: &String) -> usize {
    barcodes
        .lines()
        .map(|barcode| instruction_length(barcode))
        .sum()
}


/// Part 2 - Join the lines into a single barcode and find the shortest repeatable chunk
fn instruction_length_as_combined_barcode(barcodes: &String) -> usize {
    instruction_length(&barcodes.lines().join(""))
}

#[cfg(test)]
mod tests {
    use crate::day_4::*;

    #[test]
    fn can_verify_count() {
        assert!(is_valid(&"rgbrgbrgbr", 3));
        assert!(!is_valid(&"rgbrgbrgbr", 2));

        assert!(is_valid(&"?rv", 2));
        assert!(!is_valid(&"?rv", 1));

        assert!(is_valid(&"??b?????", 1));
        assert!(is_valid(&"???", 1));
    }

    #[test]
    fn can_find_valid_repeat() {
        assert_eq!(instruction_length(&"rgbrgbrgbr"), 3);
        assert_eq!(instruction_length(&"?rv"), 2);
        assert_eq!(instruction_length(&"o??v???y"), 5);
        assert_eq!(instruction_length(&"??bg?v??"), 4);
        assert_eq!(instruction_length(&"??b?????"), 1);
        assert_eq!(instruction_length(&"???"), 1);
    }

    #[test]
    fn can_sum_instruction_lengths() {
        let barcodes = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???"
        .to_string();

        assert_eq!(sum_instruction_lengths(&barcodes), 16);
    }

    #[test]
    fn can_find_instruction_length_for_combined_barcode() {
        let barcodes = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r"
        .to_string();

        assert_eq!(instruction_length_as_combined_barcode(&barcodes), 16);
    }
}
