use crate::prelude::*;
use aoc26_macros::Aoc26Day;

use super::logic::solve_part_one;
use super::model::Tile09;
use super::parsing::parse_input;

#[derive(Default, Aoc26Day)]
pub struct Day09 {
    grid: Grid<Tile09>,
}

impl Aoc26Solution for Day09 {
    fn parse_input(&mut self, input: String) {
        self.grid = parse_input(&input);
    }

    fn solve_part_one(&mut self) -> Option<String> {
        Some(solve_part_one(&self.grid))
    }

    // fn solve_part_two(&mut self) -> Option<String> {
    //     todo!();
    // }
}
