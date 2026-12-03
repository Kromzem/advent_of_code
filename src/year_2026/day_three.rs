use crate::{Grid, Puzzle, PuzzleInput};

pub struct Day3 {
    input: Input,
}

impl Puzzle<Input> for Day3 {
    fn year() -> usize {
        2026
    }

    fn day() -> usize {
        3
    }

    fn new() -> Self {
        Self::from_input(Self::load_input())
    }

    fn solve_part_one(&self) -> i64 {
        let mut count = 0;
        let y_bound = self.input.grid.data.len();
        for y in 0..(y_bound - 1) {
            let row = &self.input.grid.data[y];
            let x_bound = row.len();

            for x in 0..(x_bound - 1) {
                if !row[x] {
                    continue;
                }

                let bound = (x_bound - x).min(y_bound - y);
                for i in 1..bound {
                    if self.input.grid.data[y + i][x]
                        && self.input.grid.data[y + i][x + i]
                        && self.input.grid.data[y][x + i]
                    {
                        count += 1;
                    }
                }
            }
        }

        count
    }

    fn solve_part_two(&self) -> i64 {
        let mut count = 0;
        let y_bound = self.input.grid.data.len();
        for y in 0..(y_bound - 1) {
            let row = &self.input.grid.data[y];
            let x_bound = row.len();

            for x in 0..(x_bound - 1) {
                if !row[x] {
                    continue;
                }

                for i in 1..(x_bound - x) {
                    for tilt in 0..(y_bound - y) {
                        if x < tilt {
                            break;
                        }

                        if self.is_tree(x + i, y + tilt)
                            && self.is_tree(x + i - tilt, y + i + tilt)
                            && self.is_tree(x - tilt, y + i)
                        {
                            count += 1;
                        }
                    }
                }
            }
        }

        count
    }

    fn from_input(input: Input) -> Self {
        Self { input }
    }
}

impl Day3 {
    fn is_tree(&self, x: usize, y: usize) -> bool {
        self.input.grid.get(x, y).unwrap_or(false)
    }
}

pub struct Input {
    grid: Grid<bool>,
}

impl PuzzleInput for Input {
    fn parse(input: &str) -> Self {
        let data = input
            .lines()
            .into_iter()
            .map(|x| x.chars().map(|y| y == '#').collect())
            .collect();

        Self {
            grid: Grid::new(data),
        }
    }
}

#[test]
pub fn test_day_three_part_one() {
    let input = Input::parse(
        r"#.#.#
.....
#.#.#
.....
#.#.#",
    );

    let puzzle = Day3::from_input(input);
    assert_eq!(5, puzzle.solve_part_one());
}

#[test]
pub fn test_day_three_part_two() {
    let input = Input::parse(
        r"..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
    );

    let puzzle = Day3::from_input(input);
    assert_eq!(6, puzzle.solve_part_two());

    let input = Input::parse(
        r"#.###
.##.#
##.##
.#.#.
.##.#",
    );

    let puzzle = Day3::from_input(input);
    assert_eq!(5, puzzle.solve_part_two());
}
