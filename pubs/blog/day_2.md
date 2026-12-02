---
day: 2
tags: [post]
header: 'Day 2: Fulminating Farmland'
---

Today we're tracking a robot as it moves between rainbow coloured waypoints. It is a proxy for 
some modulo six maths. 

I pondered enumerating the six colours, but I was only converting the char into an enum value to 
convert it into a number anyway, so I went with the existing chars. That means I don't need 
specific input parsing as the logic will work on strings anyway.

## Part 1

For this I need to be able to calculate the distance taken each step, then reduce over the full 
string summing the steps taken.

First some tests

```rust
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
}
```

I need to be able to treat the waypoint colours as numbers, so I'll write a converter.

```rust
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
```

On to calculating the step. There is a special case for when the waypoint colour matches, as 
that should move six steps to the next match rather than stay on the matching one. Otherwise, it 
is the difference between the two, mod 6.

I always prefer to be working in unsigned numbers, and because of the mod 6, we can add 6 to 
ensure that the number stays positive. It is also simpler to pass in the current running total 
in rather than tracking a separate position, as that mod 6 gives the position of the current 
waypoint in the sequence.

```rust
fn calculate_waypoint_distance(current: usize, next: char) -> usize {
    if let Some(pos) = position(&next) {
        let current_waypoint = current % 6;
        
        if pos == current_waypoint {
            6
        } else {
            // +6 is a no-op dur to modulo 6 maths, but keeps everything positive
            (6 + pos - current_waypoint) % 6
        }
    } else {
        0
    }
}
```

That is passing, so I can plug the examples from the puzzle into a test for the puzzle work.

```rust
#[test]
fn can_calculate_distance_travelled() {
    assert_eq!(calculate_distance_travelled(&"obbvb".to_string()), 16);
    assert_eq!(calculate_distance_travelled(&"roygbv".to_string()), 11);
    assert_eq!(calculate_distance_travelled(&"vbgyor".to_string()), 30);
    assert_eq!(calculate_distance_travelled(&"vvvvvv".to_string()), 35);
}
```

The actual calculation can be done with a `fold` over the characters in the string.

```rust
fn calculate_distance_travelled(waypoints: &String) -> usize {
    waypoints
        .chars()
        .fold(0, |pos, next| pos + calculate_waypoint_distance(pos, next))
}
```

That solves part one, and gets the star.

## Part 2

The aim is now to rearrange the list of waypoints to maximise the distance travelled. As pointed 
out in the puzzle, the furthest is always the current colour, then the previous colour and so on.
This means sorting the colours in reverse order (but with red sorted as 6 rather than 0) will 
give the longest journey.

I can create a test from the examples.

```rust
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
```

I update the position function to give the ordering we need, and the change from 0 to 6 for red 
works with the existing code due to the mod 6 maths.

```diff
  fn position(colour: &char) -> Option<usize> {
      match colour {
-          'r' => Some(0),
+          'r' => Some(6),
          'o' => Some(1),
          'y' => Some(2),
          'g' => Some(3),
          'b' => Some(4),
          'v' => Some(5),
          _ => None,
      }
  }
```

Then the solution is the same as part one, with a reverse sort by position added in.

```rust
fn calculate_furthest_distance_possible(waypoints: &String) -> usize {
    waypoints
        .chars()
        .sorted_by(|a, b| position(b).cmp(&position(a)))
        .fold(0, |pos, next| pos + calculate_waypoint_distance(pos, next))
}
```

And that's two stars for day two.