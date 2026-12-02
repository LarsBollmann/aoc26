use aoc26::{input::get_input, timed};
use itertools::Itertools;

const DAY: usize = 2;
type Input = Vec<Color>;

#[derive(Debug, Clone, Copy, Hash, Eq, PartialEq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    const ALL: [Color; 6] = [
        Color::Red,
        Color::Orange,
        Color::Yellow,
        Color::Green,
        Color::Blue,
        Color::Violet,
    ];

    // Return the numerical distance between an initial and a target color
    fn diff(&self, other: &Self) -> usize {
        let l_pos = *self as usize;
        let r_pos = *other as usize;

        // Wrap around if index of initial color is larger than target
        if l_pos >= r_pos {
            return r_pos + 6 - l_pos;
        }
        // Diference between initial color and target
        r_pos - l_pos
    }
}

// Get color rhs to the left from lhs
impl std::ops::Sub<usize> for &Color {
    type Output = Color;

    fn sub(self, rhs: usize) -> Self::Output {
        let index = *self as usize;
        Color::ALL[(index + 6 - rhs % 6) % 6]
    }
}

impl From<char> for Color {
    fn from(value: char) -> Self {
        match value {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            _ => panic!("Unexpected Input"),
        }
    }
}

fn parse_input(input_str: &str) -> Input {
    input_str.trim().chars().map(Color::from).collect()
}

fn part_one(input: Input) -> usize {
    let mut acc = Color::Red.diff(&input[0]);
    for (i, item) in input[..input.len() - 1].iter().enumerate() {
        acc += item.diff(&input[i + 1]);
    }
    acc
}

fn part_two(input: Input) -> usize {
    let mut occurences = input.iter().counts();
    let mut current_color = Color::Red;
    let mut acc = 0;

    while !occurences.is_empty() {
        for i in 0..=5_usize {
            let next_best_color = &current_color-i;
            let value = occurences.get_mut(&next_best_color);
            
            if let Some(count) = value {
                *count -= 1;
                if *count == 0 {
                    occurences.remove(&next_best_color);
                }
                acc += 6-i;
                current_color = next_best_color;
                break;
            }
        }
    }

    acc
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
        assert_eq!(part_one(input), 16);
    }

    #[test]
    fn test_part_two() {
        let input = parse_input("rybryb");
        assert_eq!(part_two(input), 32);
    }
}
