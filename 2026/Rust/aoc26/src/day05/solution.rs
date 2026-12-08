use aoc26_macros::Aoc26Day;

use crate::prelude::*;

use super::logic::{solve_part_one, solve_part_two};
use super::model::Microwave;
use super::parsing::parse_input;

#[derive(Default, Aoc26Day)]
pub struct Day05 {
    microwave: Microwave,
}

impl Aoc26Solution for Day05 {
    fn parse_input(&mut self, input: String) {
        self.microwave = parse_input(&input);
    }

    fn solve_part_one(&mut self) -> Option<String> {
        Some(solve_part_one(&self.microwave))
    }

    fn solve_part_two(&mut self) -> Option<String> {
        Some(solve_part_two(&self.microwave))
    }
}
