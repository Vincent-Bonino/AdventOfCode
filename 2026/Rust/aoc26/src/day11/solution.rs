use aoc26_macros::Aoc26Day;

use crate::prelude::*;

use super::logic::{solve_part_one, solve_part_two};
use super::model::Operation;
use super::parsing::parse_input;

#[derive(Default, Aoc26Day)]
pub struct Day11 {
    operations: Vec<Operation>,
}

impl Aoc26Solution for Day11 {
    fn parse_input(&mut self, input: String) {
        self.operations = parse_input(&input);
    }

    fn solve_part_one(&mut self) -> Option<String> {
        Some(solve_part_one(&self.operations))
    }

    fn solve_part_two(&mut self) -> Option<String> {
        Some(solve_part_two(&self.operations))
    }
}
