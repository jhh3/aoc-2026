//! Day 1: Dusty Shed
//!
//! Part 1: multiply the three IDs that appear most often.
//! Part 2: multiply the three IDs that appear least often.

use std::collections::HashMap;

/// Counts each ID and returns (id, count) pairs, least common first.
fn counts_least_first(input: &str) -> Vec<(u64, usize)> {
    // id -> how many times it appears
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let id: u64 = line.parse().expect("every line should be a number");
        *counts.entry(id).or_insert(0) += 1;
    }

    // A HashMap has no order, so move the pairs into a Vec and sort it.
    // Sorting by the tuple (count, id) orders by count, and breaks ties by
    // the smaller ID so the order is always the same.
    let mut pairs: Vec<(u64, usize)> = counts.into_iter().collect();
    pairs.sort_by_key(|&(id, count)| (count, id));
    pairs
}

/// Multiplies the IDs of the first three entries of a ranked list.
fn multiply_top_three(ranked: &[(u64, usize)]) -> u64 {
    // The puzzle assumes a clear top three. Warn if 3rd and 4th place are tied.
    if ranked.len() > 3 && ranked[2].1 == ranked[3].1 {
        eprintln!("warning: 3rd and 4th place are tied: {:?}", &ranked[..4]);
    }
    ranked.iter().take(3).map(|&(id, _count)| id).product()
}

fn part1(input: &str) -> u64 {
    let mut ranked = counts_least_first(input);
    ranked.reverse(); // most common first
    multiply_top_three(&ranked)
}

fn part2(input: &str) -> u64 {
    multiply_top_three(&counts_least_first(input))
}

fn main() {
    let input = aoc_2026::read_input(1);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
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

    #[test]
    fn part2_example() {
        // 55 appears once, 45 twice, 78 three times: 55 * 45 * 78.
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
