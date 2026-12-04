use std::collections::HashSet;

use solutions::input;

fn part1(input: &str) -> usize {
    let mut count = 0;

    for line in input.lines() {
        let colors: HashSet<char> = line.chars().filter(|&ch| ch != '?').collect();
        let unique = colors.len();
        if unique <= 1 {
            count += 1;
            continue;
        }

        let mut final_instruction: usize = 0;

        for instruction_len in unique..=line.len() {
            let mut next_instruction = false;

            for instruction_index in 0..instruction_len {
                let bytes = line.as_bytes();
                let mut cmp_index = instruction_len + instruction_index;
                let mut expected = bytes[instruction_index];

                while cmp_index < line.len() {
                    if expected == b'?' {
                        expected = bytes[cmp_index];
                    }

                    if bytes[cmp_index] != b'?' && expected != bytes[cmp_index] {
                        // not match, instruction is wrong, should be next instruction
                        next_instruction = true;
                        break;
                    }

                    cmp_index += instruction_len;
                }

                if next_instruction {
                    break;
                }
            }

            if next_instruction {
                continue;
            }

            final_instruction = instruction_len;
            break;
        }

        count += final_instruction;
    }

    count
}

fn part2(input: &str) -> usize {
    let transformed_input = input.replace("\n", "");

    part1(&transformed_input)
}

fn main() {
    let day_input = input::read_input("inputs/day04.txt");
    let input = day_input.trim();
    let part1_output = part1(input);
    let part2_output = part2(input);

    println!("Part 1: {}", part1_output);
    println!("Part 2: {}", part2_output);
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???";
    const EXAMPLE_PART2: &str =
        "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";

    #[test]
    fn part1_single_barcodes() {
        assert_eq!(part1("rgbrgbrgbr"), 3);
        assert_eq!(part1("?rv"), 2);
        assert_eq!(part1("o??v???y"), 5);
        assert_eq!(part1("??bg?v??"), 4);
        assert_eq!(part1("??b?????"), 1);
        assert_eq!(part1("???"), 1);
    }

    #[test]
    fn part1_example_total() {
        assert_eq!(part1(EXAMPLE), 16);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE_PART2), 16);
    }
}
