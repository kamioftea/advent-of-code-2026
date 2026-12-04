---
day: 3
tags: [post]
header: 'Day 3: Foggy Forest'
---

The dreaded grid puzzle. In this case finding squares where each corner is a tree.

## Parse input

From previous year's experience I usually represent these as a `HashSet` of coordinates. However, 
in this one I care about trees that are on the same row, forming the top edge of a square. Hence,
I'm going to start with a `Vec` of rows, each row being a `Vec` of the x-coordinates on that row 
that contain a tree.

```rust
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
```

Testing grids is awkward because it ends up quite verbose, more on that later.

I also find it useful to contain the grid in a struct, and I can implement `From<&String>` to 
cover the parsing.

```rust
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
```

## Part 1

Once I have two corners of a square, the other two can be calculated. So, for each pair of trees 
on a row, I can check if the other two corners exist by finding the row `x2 - x1` rows down, and 
seeing if there are also trees in the same positions there. First some verbose test inputs and a 
test.

```rust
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
```

`itertools` has `array_combinations` that lets me take each pair on a row. So I can use that to map 
each row to the count of valid squares that have their top edge in that row. Then I can sum 
those counts.

```rust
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
```

That passes the tests and solves part 1 for a star.

## Part 2

Part 2 now adds rotated squares into the mix. This means I can't use my 'cheat' to be able to 
assume the top edges are all aligned to a row. This means it's better to get all the tree 
combinations and see if they map to a square. 

Doing this we lose some other assumptions I was relying on: the top two will appear in order, 
and we don't duplicate squares by finding the same square from extending from multiple sides. I 
fix this by extending the square in both directions, and returning the sorted vertices of any valid 
squares, so that `unique` can remove the duplicates.

First, I'll update the existing data structure. Width and Height have not been needed, so I can 
drop those too. Further, the possible squares will often extend outside the grid, so I'll use 
isize instead of usize and rely on the -ve coordinates not matching any trees in the set.

This does also make the `can_parse_input` test easier to express.

```rust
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

impl From<&String> for Forest {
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
```

Onto implementing counting rotated squares. This is a superset of the non-rotated squares, so 
I'll make `count_squares` take a flag to indicate if rotated squares should be included in the 
count, and add some new tests.

```rust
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
```

The plan is:

- Take each combination of vertices
- If they're not on a single row, filter them out if we're solving part 1 (based on the flag)
- `flat_map` to the two possible squares that can be extrapolated from that line
- Filter out squares that don't have trees at each corner
- Normalise the squares by sorting the vertices
- Count the unique squares

This can be mapped to a chain of calls. I initially had the `flatmap` return sorted 
`Vec<Tree>`s, but it is more efficient to pass arrays, even if it does make the sorting ugly.

```rust
impl Forest {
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
```

That passes the tests and earns the second star.
