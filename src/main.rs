use anyhow::Result;
use std::{array::from_fn, fs, time::Instant};

use anyhow::bail;

// mod year_2024;
mod year_2026;

fn main() {
    let puzzle = year_2026::day_three::Day3::new();
    perform_solution("Part 1", || puzzle.solve_part_one());
    perform_solution("Part 2", || puzzle.solve_part_two());
}

fn perform_solution(name: &str, func: impl Fn() -> i64) {
    let now = Instant::now();
    let solution = func();
    let duration = now.elapsed();

    println!(
        "Solution {} ({}ms): {}",
        name,
        duration.as_millis(),
        solution
    );
}

pub trait Puzzle<T>
where
    T: PuzzleInput,
{
    fn year() -> usize;
    fn day() -> usize;

    fn new() -> Self;
    fn from_input(input: T) -> Self;

    fn load_input() -> T {
        let year = Self::year();
        let day = Self::day();

        println!("Load input for year {year} day {day}");

        T::parse(
            fs::read_to_string(format!("./inputs/{year}/{day}.txt"))
                .expect("Cannot read input file")
                .as_str(),
        )
    }

    fn solve_part_one(&self) -> i64;
    fn solve_part_two(&self) -> i64;
}

pub trait PuzzleInput {
    fn parse(input: &str) -> Self;
}

struct Grid<T> {
    data: Vec<Vec<T>>,
}

impl<T> Grid<T>
where
    T: Clone + Copy,
{
    fn new(data: Vec<Vec<T>>) -> Grid<T> {
        Grid { data }
    }

    fn get(&self, x: usize, y: usize) -> Option<T> {
        self.data
            .get(y)
            .and_then(|r| r.get(x))
            .and_then(|c| Some(*c))
    }

    fn insert(&mut self, x: usize, y: usize, value: T) -> Result<()> {
        let Some(row) = self.data.get_mut(y) else {
            bail!("Invalid row")
        };

        if x >= row.len() {
            bail!("Invalid column")
        }

        row[x] = value;

        Ok(())
    }
}
