use aoc26::{input::get_input, timed};

const DAY: usize = __DAY__;
type Input = Vec<String>;

fn parse_input(input_str: &str) -> Input {
    input_str.lines().map(String::from).collect()
}

fn part_one(input: Input) -> usize {
    let _ = input;
    0
}

fn part_two(input: Input) -> usize {
    let _ = input;
    0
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
        assert_eq!(part_one(input), 0);
    }

    #[test]
    fn test_part_two() {
        let input = parse_input(&get_example(DAY));
        assert_eq!(part_two(input), 0);
    }
}
