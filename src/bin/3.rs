use std::collections::{HashMap, HashSet};

use aoc26::{input::get_input, timed};

const DAY: usize = 3;
type Input = HashSet<(usize, usize)>;

fn parse_input(input_str: &str) -> Input {
     input_str
        .lines()
        .enumerate()
        .flat_map(|(i, line)| {
            line.trim()
                .chars()
                .enumerate()
                .filter_map(move |(j, c)| match c {
                    '#' => Some((i, j)),
                    '.' => None,
                    _ => panic!("Unexpected input"),
                })
        })
        .collect()
}

fn part_one(positions: Input) -> usize {
    let mut count = 0;

    for square in &positions {
        for other_square in &positions {
            // Only check squares on the same row to the right of the current square
            if (other_square.1 != square.1) | (other_square.0 <= square.0) {
                continue;
            }
            let i = other_square.0 - square.0;

            if positions.contains(&(square.0 + i, square.1))
                && positions.contains(&(square.0, square.1 + i))
                && positions.contains(&(square.0 + i, square.1 + i))
            {
                count += 1;
            }
        }
    }

    count
}

fn part_two(positions: Input) -> usize {
    let mut count = 0;

    for square in &positions {
        for other_square in &positions {
            if (other_square.0 <= square.0) | (other_square.1 < square.1) {
                continue;
            }
            let i = other_square.0 - square.0;
            let j = other_square.1 - square.1;

            if positions.contains(&(square.0 + i, square.1 + j))
                && positions.contains(&(square.0 - j, square.1 + i))
                && positions.contains(&(square.0 - j + i, square.1 + i + j))
            {
                count += 1;
            }
        }
    }
    count
}

fn main() {
    let input_string = get_input(DAY);
    let input = parse_input(&input_string);

    timed("Part one", || part_one(input.clone()));
    timed("Part two", || part_two(input));
}

#[cfg(test)]
mod tests {
    use super::*;
    use aoc26::input::get_example;

    #[test]
    fn test_part_one() {
        let input = parse_input(&get_example(DAY));
        assert_eq!(part_one(input), 5);
    }

    #[test]
    fn test_part_two() {
        let input = parse_input(&get_example(DAY));
        assert_eq!(part_two(input), 6);
    }
}
