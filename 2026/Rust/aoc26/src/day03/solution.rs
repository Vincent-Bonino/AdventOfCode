use aoc26_macros::Aoc26Day;

use crate::prelude::*;

use super::logic::{solve_part_one, solve_part_two};
use super::model::ForestMap;
use super::parsing::parse_input;

#[derive(Default, Aoc26Day)]
pub struct Day03 {
    forest_map: ForestMap,
}

impl Aoc26Solution for Day03 {
    fn parse_input(&mut self, input: String) {
        self.forest_map = parse_input(&input)
    }

    fn solve_part_one(&mut self) -> Option<String> {
        Some(solve_part_one(&self.forest_map))
    }

    fn solve_part_two(&mut self) -> Option<String> {
        Some(solve_part_two(&self.forest_map))
    }
}
