use std::collections::HashMap;

use solutions::input;

fn part1(input: &str) -> usize {
    let pattern: Vec<char> = "roygbv".chars().collect();
    let mut distance = 0;

    for target in input.chars() {
        distance += 1;

        while target != pattern[distance % pattern.len()] {
            distance += 1;
        }
    }

    distance
}

fn part2(input: &str) -> usize {
    let mut counts: HashMap<char, usize> = HashMap::new();

    for target in input.chars() {
        *counts.entry(target).or_insert(0) += 1;
    }

    let mut rearranged_input = String::new();
    // greedy order: from each color the farthest next one is itself, then the one before i
    for color in "rvbgyo".chars() {
        let count = counts.get(&color).copied().unwrap_or(0);
        for _ in 0..count {
            rearranged_input.push(color);
        }
    }

    part1(&rearranged_input)
}

fn main() {
    let day_input = input::read_input("inputs/day02.txt");
    let input = day_input.trim();
    let distance_part1 = part1(input);
    let distance_part2 = part2(input);

    println!("Distance part 1: {}", distance_part1);
    println!("Distance part 2: {}", distance_part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples_part1() {
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn examples_part2() {
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
