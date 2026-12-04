use solutions::input;

fn fits(barcode: &[u8], period: usize) -> bool {
    for start in 0..period {
        let mut expected = b'?';

        for &color in barcode[start..].iter().step_by(period) {
            if color == b'?' {
                continue;
            }

            if expected == b'?' {
                expected = color;
            } else if expected != color {
                return false;
            }
        }
    }

    true
}

fn min_instructions(barcode: &str) -> usize {
    // since it's ASCII it's simplier to work with bytes (1b each char)
    let bytes = barcode.as_bytes();

    (1..=bytes.len())
        .find(|&period| fits(bytes, period))
        .unwrap_or(0)
}

fn part1(input: &str) -> usize {
    // for each line find min instruction
    // summarize it
    input.lines().map(min_instructions).sum()
}

fn part2(input: &str) -> usize {
    min_instructions(&input.replace("\n", ""))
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
    const EXAMPLE_PART2: &str = "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r";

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
    fn part1_edge_cases() {
        // the whole barcode is the only list that fits
        assert_eq!(part1("rg"), 2);
        // a group that starts with an unreadable color
        assert_eq!(part1("?rr?g"), 4);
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
