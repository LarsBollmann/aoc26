use std::collections::HashMap;

use aoc26::{input::get_input, timed};
use itertools::Itertools;

const DAY: usize = 1;
type Input = Vec<usize>;

fn parse_input(input_str: &str) -> Input {
    input_str.lines().filter_map(|s| s.parse().ok()).collect()
}

fn sort_occurences(input: Input) -> Vec<usize> {
    let mut occurences: HashMap<usize, usize> = HashMap::new();
    for number in input {
        *occurences.entry(number).or_default() +=1
    }
    occurences
        .into_iter()
        .sorted_by_key(|item| item.1)
        .map(|item| item.0)
        .collect_vec()
}

fn part_one(input: Input) -> usize {
        sort_occurences(input)
        .into_iter()        
        .rev()
        .take(3)
        .reduce(|last, item| last * item)
        .unwrap()
}

fn part_two(input: Input) -> usize {
        sort_occurences(input)
        .into_iter()        
        .take(3)
        .reduce(|last, item| last * item)
        .unwrap()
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
        assert_eq!(part_one(input), 186276);
    }

    #[test]
    fn test_part_two() {
        let input = parse_input(&get_example(DAY));
        assert_eq!(part_two(input), 193050);
    }
}
