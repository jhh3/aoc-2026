//! Day 1: Dusty Shed
//!
//! Part 1: find the three IDs that appear most often in the list and multiply them.

use std::collections::HashMap;

fn part1(input: &str) -> u64 {
    // 1. Count how many times each ID appears: id -> count.
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let id: u64 = line.parse().expect("every line should be a number");
        *counts.entry(id).or_insert(0) += 1;
    }

    // 2. Turn the map into a list of (id, count) and sort it, most common first.
    //    Ties are broken by the smaller ID so the order is always the same.
    let mut by_count: Vec<(u64, usize)> = counts.into_iter().collect();
    by_count.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));

    // The puzzle assumes a clear top three. Warn if 3rd and 4th place are tied.
    if by_count.len() > 3 && by_count[2].1 == by_count[3].1 {
        eprintln!("warning: 3rd and 4th most common IDs are tied: {:?}", &by_count[..4]);
    }

    // 3. Multiply the top three IDs together.
    by_count.iter().take(3).map(|&(id, _count)| id).product()
}

fn main() {
    let input = aoc_2026::read_input(1);
    println!("Part 1: {}", part1(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    #[test]
    fn part1_example() {
        // 57 appears 6 times, 43 five times, 76 four times: 57 * 43 * 76.
        assert_eq!(part1(EXAMPLE), 186276);
    }
}
