use std::collections::HashSet;

use solutions::input;

fn explore(button: &str, value: usize) -> usize {
    if let Some(rest) = button.strip_prefix("*") {
        let command: usize = rest.parse().expect("not a number");
        command * value
    } else if let Some(rest) = button.strip_prefix("/") {
        let command: usize = rest.parse().expect("not a number");
        value / command
    } else if button == "oct" {
        format!("{value:o}").parse().expect("not a number")
    } else if button == "bksp" {
        value / 10
    } else if let Some((from, to)) = button.split_once("->") {
        value
            .to_string()
            .replace(from, to)
            .parse()
            .expect("not a number")
    } else {
        format!("{value}{button}").parse().expect("not a number")
    }
}

fn backtrack(buttons: &[&str], level: usize, value: usize, result: &mut HashSet<usize>) {
    if level == 0 {
        return;
    }

    for &button in buttons {
        let count_value = explore(button, value);
        if count_value != value {
            result.insert(count_value);
            backtrack(buttons, level - 1, count_value, result);
        }
    }
}

fn backtrack_part2(buttons: &[&str], value: usize, result: &mut HashSet<usize>) {
    for &button in buttons {
        let count_value = explore(button, value);
        if count_value < 10000 && count_value != value {
            if result.insert(count_value) {
                backtrack_part2(buttons, count_value, result);
            }
        }
    }
}

fn part1(input: &str) -> usize {
    let buttons: Vec<&str> = input
        .split_whitespace()
        .map(|button| button.trim_matches(['[', ']']))
        .collect();
    let mut result: HashSet<usize> = HashSet::new();

    backtrack(&buttons, 3, 0, &mut result);
    result.iter().sum()
}

fn part2(input: &str) -> usize {
    let buttons: Vec<&str> = input
        .split_whitespace()
        .map(|button| button.trim_matches(['[', ']']))
        .collect();
    let mut result: HashSet<usize> = HashSet::new();

    backtrack_part2(&buttons, 0, &mut result);
    result.iter().sum()
}

fn main() {
    let day_input = input::read_input("inputs/day05.txt");
    let input = day_input.trim();
    let part1_output = part1(input);
    let part2_output = part2(input);

    println!("Part 1: {}", part1_output);
    println!("Part 2: {}", part2_output);
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 4268);
    }

    #[test]
    fn explore_buttons() {
        // append a digit
        assert_eq!(explore("3", 0), 3);
        assert_eq!(explore("3", 3), 33);
        // multiply
        assert_eq!(explore("*11", 0), 0);
        assert_eq!(explore("*11", 123), 1353);
        // divide, rounded down
        assert_eq!(explore("/7", 118), 16);
        assert_eq!(explore("/7", 16), 2);
        // replace digits
        assert_eq!(explore("1->8", 101), 808);
        assert_eq!(explore("0->8", 0), 8);
        // octal representation
        assert_eq!(explore("oct", 123), 173);
        assert_eq!(explore("oct", 173), 255);
        // backspace
        assert_eq!(explore("bksp", 26), 2);
        assert_eq!(explore("bksp", 2), 0);
        assert_eq!(explore("bksp", 0), 0);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 35332647);
    }
}
