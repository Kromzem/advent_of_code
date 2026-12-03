use std::collections::HashMap;

use crate::{Puzzle, PuzzleInput};

pub struct Day1 {
    counts: Vec<(u32, u32)>,
}

impl Puzzle<Input> for Day1 {
    fn year() -> usize {
        2026
    }

    fn day() -> usize {
        1
    }

    fn new() -> Self {
        let input = Self::load_input();

        Self::from_input(input)
    }

    fn solve_part_one(&self) -> i64 {
        let mut multi = 0;
        for x in self.counts.iter().rev().take(3).enumerate() {
            if x.0 == 0 {
                multi = x.1 .0;
            } else {
                multi *= x.1 .0;
            }
        }

        multi as i64
    }

    fn solve_part_two(&self) -> i64 {
        let mut multi = 0;
        for x in self.counts.iter().take(3).enumerate() {
            if x.0 == 0 {
                multi = x.1 .0;
            } else {
                multi *= x.1 .0;
            }
        }

        multi as i64
    }

    fn from_input(input: Input) -> Self {
        let mut counts = HashMap::new();
        for x in input.numbers.into_iter() {
            let num = counts.entry(x).or_insert(0);
            *num += 1;
        }

        let mut counts = counts.into_iter().collect::<Vec<_>>();
        counts.sort_unstable_by_key(|x| x.1);

        Self { counts }
    }
}

pub struct Input {
    numbers: Vec<u32>,
}

impl PuzzleInput for Input {
    fn parse(input: &str) -> Self {
        Self {
            numbers: input.lines().map(|x| str::parse(x).unwrap()).collect(),
        }
    }
}
