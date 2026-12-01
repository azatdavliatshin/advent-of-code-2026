use solutions::input;
use std::collections::HashMap;

/// IDs sorted by frequency, most common first.
fn ids_by_frequency(input: &str) -> Vec<u64> {
    let mut counts: HashMap<u64, u32> = HashMap::new();
    for line in input.lines() {
        let id: u64 = line.parse().expect("not a number");
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut pairs: Vec<(u64, u32)> = counts.into_iter().collect();
    pairs.sort_by(|a, b| b.1.cmp(&a.1));
    pairs.into_iter().map(|p| p.0).collect()
}

fn part1(input: &str) -> u64 {
    ids_by_frequency(input).iter().take(3).product()
}

fn part2(input: &str) -> u64 {
    ids_by_frequency(input).iter().rev().take(3).product()
}

fn main() {
    let day_input = input::read_input("inputs/day01.txt");
    println!("part 1: {}", part1(&day_input));
    println!("part 2: {}", part2(&day_input));
}
