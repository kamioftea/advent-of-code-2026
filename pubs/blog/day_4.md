---
day: 4
tags: [post]
header: 'Day 4: Perilous Pier'
---

Today is rainbow coloured barcodes. I found it difficult to reason about at first, but once I 
managed to form a plan I was quite happy with my solution.

As with day 2, there was no real benefit in parsing the input into anything specific, the 
char-as-colour is clear enough on its own.

## Part one

After some thinking, I decided that the barcodes were short enough that I could brute force a 
solution. I.e. see if all the chunks of one were valid as a single pattern, then pairs, and so 
on. There were no barcodes longer than about 8 chars so this wouldn't be too exponential.

This is further broken down into two parts. First I need to be able to test if a specific 
pattern size. Then I need to call this repeatedly with increasing sizes until a match is found, 
or we reach the length of the string which by definition is valid. 

So first a test from the puzzle description of some valid and invalid sizes.

```rust
#[test]
fn can_verify_count() {
    assert!(is_valid(&"rgbrgbrgbr", 3));
    assert!(!is_valid(&"rgbrgbrgbr", 2));
    
    assert!(is_valid(&"?rv", 2));
    assert!(!is_valid(&"?rv", 1));
    
    assert!(is_valid(&"??b?????", 1));
    assert!(is_valid(&"???", 1));
}
```

The plan for implementing this is to start with the repeated chunk being entirely `?`s. We take 
the input string in chunks of the input string, and compare each char in the chunk. 

 * If they are different colours (not `?`) then we can fail immediately
 * If the barcode has a colour set, but the repeating chunk doesn't, then update that char in 
   the repeating chunk to that colour too, as future chunks will also need to match to be valid 
 * Note that both of these require the barcode char not to be `?`, so we can skip those that are `?`

If we reach the end without a conflict, then there is at least one chunk of that length that is 
valid for that barcode.

```rust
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
```

That passing, I can implement testing increasing chuck sizes, returning the length of the string if 
all the smaller chunks fail.

```rust
#[test]
fn can_find_valid_repeat() {
    assert_eq!(instruction_length(&"rgbrgbrgbr"), 3);
    assert_eq!(instruction_length(&"?rv"), 2);
    assert_eq!(instruction_length(&"o??v???y"), 5);
    assert_eq!(instruction_length(&"??bg?v??"), 4);
    assert_eq!(instruction_length(&"??b?????"), 1);
    assert_eq!(instruction_length(&"???"), 1);
}

fn instruction_length(barcode: &str) -> usize {
    for len in 1..barcode.len() {
        if is_valid(barcode, len) {
            return len;
        }
    }
    
    barcode.len()
}
```

Finally, I need to repeat that for each line of the input

```rust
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

fn sum_instruction_lengths(barcodes: &String) -> usize {
    barcodes
        .lines()
        .map(|barcode| instruction_length(barcode))
        .sum()
}
```

That passes, earning a star.

## Part two

For this I now need to treat all the lines as a single barcode. This is where I worry that my 
repetitive searching is going to blow up, and I'll need to find something more efficient. But 
first I'll try and implement it naively.

```rust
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

fn instruction_length_as_combined_barcode(barcodes: &String) -> usize {
    instruction_length(&barcodes.lines().join(""))
}
```

This runs fine in ~75ms unoptimised for the puzzle input, which is fine. A quick solve for part 
two, and the second star.
