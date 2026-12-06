use rapidhash::RapidHashMap;

use aoc26_macros::Aoc26Day;

use crate::prelude::*;

use super::logic::{solve_part_one, solve_part_two};
use super::model::LightGrid;
use super::parsing::parse_input;

#[derive(Default, Aoc26Day)]
pub struct Day06 {
    grid: LightGrid,
}

impl Aoc26Solution for Day06 {
    fn parse_input(&mut self, input: String) {
        self.grid = parse_input(&input);
    }

    fn solve_part_one(&mut self) -> Option<String> {
        Some(solve_part_one(&self.grid))
    }

    fn solve_part_two(&mut self) -> Option<String> {
        Some(solve_part_two(&self.grid))
    }
}
