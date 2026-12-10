use rapidhash::RapidHashMap;

use aoc26_macros::Aoc26Day;

use crate::prelude::*;

use super::logic::{solve_part_one, solve_part_two};
use super::model::PositionInstruction;
use super::parsing::parse_input;

#[derive(Default, Aoc26Day)]
pub struct Day07 {
    instructions: RapidHashMap<String, PositionInstruction>,
}

impl Aoc26Solution for Day07 {
    fn parse_input(&mut self, input: String) {
        self.instructions = parse_input(&input);
    }

    fn solve_part_one(&mut self) -> Option<String> {
        Some(solve_part_one(&self.instructions))
    }

    fn solve_part_two(&mut self) -> Option<String> {
        Some(solve_part_two(&self.instructions))
    }
}
