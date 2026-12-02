use std::collections::HashMap;

use crate::{Puzzle, PuzzleInput};

pub struct Day2 {
    map: HashMap<char, i32>,
    input: Input,
}

impl Puzzle<Input> for Day2 {
    fn year() -> usize {
        2026
    }

    fn day() -> usize {
        2
    }

    fn new() -> Self {
        Self::from_input(Self::load_input())
    }

    fn solve_part_one(&self) -> i64 {
        self.solve(&self.input.way)
    }

    fn solve_part_two(&self) -> i64 {
        let mut values = self.input.way.iter().cloned().collect::<Vec<_>>();
        values.sort_unstable_by_key(|x| if *x == 'r' { 6 } else { self.map[x] - 1 });
        values.reverse();

        self.solve(&values)
    }
}

impl Day2 {
    fn from_input(input: Input) -> Self {
        let map = "roygbv"
            .chars()
            .enumerate()
            .map(|x| (x.1, x.0 as i32 + 1))
            .collect();

        Self { map, input }
    }

    fn solve(&self, way: &Vec<char>) -> i64 {
        let mut p = 1;

        let mut sum = 0;
        for next_point in way {
            let index = self.map[next_point];

            if p < index {
                sum += index - p;
            } else {
                sum += (index + self.map.len() as i32) - p;
            }

            p = index;
        }

        sum as i64
    }
}

pub struct Input {
    way: Vec<char>,
}

impl PuzzleInput for Input {
    fn parse(input: &str) -> Self {
        Self {
            way: input
                .chars()
                .filter(|x| x.is_ascii_alphanumeric())
                .collect(),
        }
    }
}

#[test]
pub fn test_day_two_part_one() {
    let input = Input::parse("roygbv");
    let puzzle = Day2::from_input(input);
    assert_eq!(11, puzzle.solve_part_one());

    let input = Input::parse("vbgyor");
    let puzzle = Day2::from_input(input);
    assert_eq!(30, puzzle.solve_part_one());
}

#[test]
pub fn test_day_two_part_two() {
    let input = Input::parse("vrvbvg");
    let puzzle = Day2::from_input(input);
    assert_eq!(33, puzzle.solve_part_two());

    let input = Input::parse("roygbvroygbvroygbv");
    let puzzle = Day2::from_input(input);
    assert_eq!(103, puzzle.solve_part_two());
}
