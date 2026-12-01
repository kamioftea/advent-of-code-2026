---
day: 1
tags: [post]
header: 'Day 1: Dusty Shed'
---

Today's puzzle was a relatively simple day one introduction, find the most common three ids in a 
list and multiply them together. I'm glad it was simple because I was feeling the (nearly) year 
since I last wrote any Rust, and brushing off the cobwebs on my usual write-up setup.

## Parsing the input

Today's input required minimal parsing, a list of integers, one per line. I can paste in the 
sample input, and write a test

```rust
#[cfg(test)]
mod tests {
    use crate::day_1::*;
    
    fn sample_input() -> String {
        "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76"
            .to_string()
    }
    
    fn sample_ids() -> Vec<usize> {
        vec![
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 
            76, 43, 78, 57, 45, 57, 76, 43, 43, 76
        ]
    }
    
    #[test]
    fn can_parse_input() {
        assert_eq!(parse_input(&sample_input()), sample_ids());
    }
}
```

The actual parsing is covered by standard library functions. `String::lines` will give an iterator
with a &str for each line, `str::parse` will give an `Option<usize>`, and we know that the input 
will meet the spec so we can safely use `flat_map` to unwrap the options, discarding anything weird 
line empty lines. 

```rust
fn parse_input(input: &String) -> Vec<usize> {
    input.lines()
        .flat_map(|id_str| id_str.parse())
        .collect()
}
```

Which passes.

## Part 1

Again a test falls quite simply out of the example data. I have a helper from previous years 
that ignores the ordering when testing collection entries, so as the order doesn't matter I'll 
use that.

```rust
#[test]
fn can_find_top_three_ids() {
    assert_contains_in_any_order(
        find_top_three_ids(&sample_ids()), 
        vec![57, 43, 76]
    );
}
```

I then spend awhile trying to find a std library/itertools function that groups the ids, before I 
find `counts` that does the next part and also maps the groups to their length. I wasted sometime 
getting the typing right on `chunk_by` but that is consecutive ids, not globally in the string.

Once I have counts, I can sort the list (using `b.cmp(a)` rather than `a.cmp(b)` to get 
descending order), and take the top three.

```rust
fn ids_by_count_desc(ids: &Vec<usize>) -> Vec<usize> {
    ids.into_iter()
        .counts()
        .into_iter()
        .sorted_by(|(_, a), (_, b)| b.cmp(a))
        .map(|(&id, _)| id)
        .collect()
}
```

The actual solution then needs to multiply those three ids.

```rust
#[test]
fn can_aggregate_ids() {
    assert_eq!(part_1(&sample_ids()), 186276);
}

fn part_1(ids: &Vec<usize>) -> usize {
    find_top_three_ids(ids).iter().product()
}
```

Plugging in the puzzle input gave the correct answer and my first star of 2026.

## Part 2

This now wants the same, but the three least common ids. I have to admit, I first swapped out 
`b.cmp(a)` for `a.cmp(b)`, ran that for the puzzle input and got the part two star.

I then split out the sorted list generation and the picking of the three relevant ids so that I 
could get the list once, then take the slice I needed for each part. First I removed the `take(3)`
and updated the test.

```rust
#[test]
fn can_find_top_three_ids() {
    assert_contains_in_any_order(
        ids_by_count_desc(&sample_ids()).into_iter().take(3).collect::<Vec<usize>>(),
        vec![57, 43, 76]
    );
}

fn ids_by_count_desc(ids: &Vec<usize>) -> Vec<usize> {
    ids.into_iter()
        .counts()
        .into_iter()
        .sorted_by(|(_, a), (_, b)| b.cmp(a))
        .map(|(&id, _)| id)
        .collect()
}
```

The aggregation could then solve both parts, returning the most and least common products as a pair.

```rust
#[test]
fn can_aggregate_ids() {
    assert_eq!(solutions(&sample_ids()), (186276, 193050));
}

fn solutions(ids: &Vec<usize>) -> (usize, usize) {
    let by_count = ids_by_count_desc(ids);
    
    (
        by_count.iter().take(3).product(),
        by_count.iter().rev().take(3).product()
    )
}
```

Cobwebs are sort of dusted off, looking forward to tomorrow...
