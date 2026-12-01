use std::{
    cmp::min_by,
    collections::{HashMap, HashSet},
    iter,
    ops::{Range, RangeInclusive},
};

use crate::{Grid, Puzzle, PuzzleInput};

pub struct Day12 {
    deltas: Vec<(isize, isize)>,
}

impl Puzzle<Input> for Day12 {
    fn year(&self) -> usize {
        2024
    }

    fn day(&self) -> usize {
        12
    }

    fn new() -> Self {
        Day12 {
            deltas: vec![(-1, 0), (1, 0), (0, -1), (0, 1)],
        }
    }

    fn solve_part_one(&self, input: &Input) -> i64 {
        
    }

    fn solve_part_two(&self, input: &Input) -> i64 {
        todo!()
    }
}

impl Day12 {
    fn get_field_data(
        &self,
        id: char,
        x: usize,
        y: usize,
        grid: &Grid<char>,
        visited: &mut HashSet<(usize, usize)>,
    ) -> (u64, u64) {
        visited.insert((x, y));

        let (mut area, mut fences) = (1, 0);
        for &(d_x, d_y) in &self.deltas {
            let Some(next_x) = x.checked_add_signed(d_x) else {
                fences += 1;
                continue;
            };

            let Some(next_y) = y.checked_add_signed(d_y) else {
                fences += 1;
                continue;
            };

            let Some(next_value) = grid.get(next_x, next_y) else {
                fences += 1;
                continue;
            };

            if next_value != id {
                fences += 1;
                continue;
            }

            if visited.contains(&(next_x, next_y)) {
                continue;
            }

            let (add_area, add_fences) = self.get_field_data(id, next_x, next_y, grid, visited);
            area += add_area;
            fences += add_fences;
        }

        (area, fences)
    }
}

fn calc_prize_for_group(group: &HashSet<(usize, usize)>) -> u64 {
    let (min_x, min_y, max_x, max_y) = (
        group.iter().map(|&(x, _)| x).min().expect("No entries"),
        group.iter().map(|&(_, y)| y).min().expect("No entries"),
        group.iter().map(|&(x, _)| x).max().expect("No entries"),
        group.iter().map(|&(_, y)| y).max().expect("No entries"),
    );

    scan_line(min_x..=max_x, min_y..=max_y, |x, y| group.contains(&(x, y)))
        + scan_line(min_y..=max_y, min_x..=max_x, |y, x| group.contains(&(x, y)))
}

fn scan_line(
    first_range: RangeInclusive<usize>,
    second_range: RangeInclusive<usize>,
    contains: impl Fn(usize, usize) -> bool,
) -> u64 {
    let mut inside = false;
    let mut fence_count = 0;

    for first in first_range {
        for second in second_range.clone() {
            if contains(first, second) {
                if !inside {
                    inside = true;
                    fence_count += 1;
                }
            } else {
                if inside {
                    inside = false;
                    fence_count += 1;
                }
            }
        }
    }

    fence_count
}

pub struct Inpu,
}

impl PuzzleInput for Input {
    fn parse(input: &str) -> Self {
        let mut groups = HashMap::new();
        for (y, l) in input.lines().enumerate() {
            for (x, c) in l.chars().enumerate() {
                let entry = groups.entry(&c).or_insert(Vec::new());
                entry.push((x, y));
            }
        }

        Input { groups }
    }
}
