use solutions::input;

fn part1(input: &str) -> usize {
    let grid: Vec<&[u8]> = input.lines().map(|line| line.as_bytes()).collect();
    let rows = grid.len();
    let columns = grid[0].len();
    let mut count = 0;

    for row in 0..rows {
        for col in 0..columns {
            let tree = grid[row][col];

            if tree != b'#' {
                continue;
            }

            let mut delta = 1;
            while col + delta < columns {
                let next_tree = grid[row][col + delta];

                if next_tree == b'#' && row + delta < rows {
                    // check for square
                    if grid[row + delta][col] == b'#' && grid[row + delta][col + delta] == b'#' {
                        count += 1;
                    }
                }

                delta += 1;
            }
        }
    }

    count
}

fn is_tree(grid: &[&[u8]], row: i32, col: i32) -> bool {
    row >= 0
        && col >= 0
        && (row as usize) < grid.len()
        && (col as usize) < grid[0].len()
        && grid[row as usize][col as usize] == b'#'
}

fn part2(input: &str) -> usize {
    let grid: Vec<&[u8]> = input.lines().map(|line| line.as_bytes()).collect();
    let rows = grid.len();
    let columns = grid[0].len();
    let mut count = 0;

    for row in 0..rows {
        for col in 0..columns {
            let tree = grid[row][col];

            if tree != b'#' {
                continue;
            }

            // find next tree
            for nrow in row..rows {
                for ncol in (col + 1)..columns {
                    let next_tree = grid[nrow][ncol];

                    if next_tree != b'#' {
                        continue;
                    }

                    // count vector
                    let (r1, c1) = (row as i32, col as i32);
                    let (r2, c2) = (nrow as i32, ncol as i32);
                    let (dr, dc) = (r2 - r1, c2 - c1);

                    let d = (r1 - dc, c1 + dr);
                    let c = (r2 - dc, c2 + dr);

                    if is_tree(&grid, d.0, d.1) && is_tree(&grid, c.0, c.1) {
                        count += 1;
                    }
                }
            }
        }
    }

    count
}

fn main() {
    let day_input = input::read_input("inputs/day03.txt");
    let input = day_input.trim();
    let part1_output = part1(input);
    let part2_output = part2(input);

    println!("Squares part 1: {}", part1_output);
    println!("Squares part 2: {}", part2_output);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(rows: &[&str]) -> String {
        rows.join("\n")
    }

    #[test]
    fn part1_one_square() {
        assert_eq!(
            part1(&map(&["#...#", ".....", ".....", ".....", "#...#"])),
            1
        );
        assert_eq!(
            part1(&map(&[".#..#", ".....", ".....", ".#..#", "....."])),
            1
        );
        assert_eq!(
            part1(&map(&[".....", ".....", ".##..", ".##..", "....."])),
            1
        );
        assert_eq!(
            part1(&map(&["#.###", ".##.#", "##.##", ".#.#.", ".##.#"])),
            1
        );
    }

    #[test]
    fn part1_two_squares() {
        assert_eq!(part1(&map(&["#..#", ".##.", ".##.", "#..#"])), 2);
        assert_eq!(
            part1(&map(&["#...#", ".....", "..#.#", ".....", "#.#.#"])),
            2
        );
        assert_eq!(
            part1(&map(&[
                "#...#..", ".......", "..#...#", ".......", "#...#..", ".......", "..#...#",
            ])),
            2
        );
        assert_eq!(
            part1(&map(&[".##..", ".##.#", ".....", "#.##.", "..##."])),
            2
        );
    }

    #[test]
    fn part1_five_squares() {
        assert_eq!(
            part1(&map(&["#.#.#", ".....", "#.#.#", ".....", "#.#.#"])),
            5
        );
    }

    #[test]
    fn part1_thirty_squares() {
        assert_eq!(
            part1(&map(&["#####", "#####", "#####", "#####", "#####"])),
            30
        );
    }

    #[test]
    fn part2_one_square() {
        assert_eq!(
            part2(&map(&["#...#", ".....", ".....", ".....", "#...#"])),
            1
        );
        assert_eq!(
            part2(&map(&[".#...", "....#", ".....", "#....", "...#."])),
            1
        );
        assert_eq!(
            part2(&map(&["..#..", ".....", "#...#", ".....", "..#.."])),
            1
        );
        assert_eq!(
            part2(&map(&[
                "....#..", ".......", "#......", ".......", "......#", ".......", "..#....",
            ])),
            1
        );
    }

    #[test]
    fn part2_six_squares() {
        assert_eq!(
            part2(&map(&[
                "#..#..#", ".......", ".......", "#..#..#", ".......", ".......", "#..#..#",
            ])),
            6
        );
        assert_eq!(
            part2(&map(&[
                "..#....", "....#..", ".#....#", "...#...", "#....#.", "..#....", "....#..",
            ])),
            6
        );
    }

    #[test]
    fn part2_five_squares() {
        assert_eq!(
            part2(&map(&["#.###", ".##.#", "##.##", ".#.#.", ".##.#"])),
            5
        );
    }

    #[test]
    fn part2_all_trees() {
        assert_eq!(
            part2(&map(&[
                "#######", "#######", "#######", "#######", "#######", "#######", "#######",
            ])),
            196
        );
    }
}
