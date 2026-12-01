//! Example of solution.
//!
//! This file only copies boilerplate to run the solution.

mod model;
mod solution;

use aoc25::prelude::*;

use solution::Day00;

fn main() {
    let mut solution: Day00 = Day00::default();

    solution.parse_file_input(true, None);
    println!("Part 1: {}", solution.solve_part_one().ok_or("TODO"));
    println!("Part 2: {}", solution.solve_part_two().ok_or("TODO"));
}
