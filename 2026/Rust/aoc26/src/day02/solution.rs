use crate::prelude::*;
use aoc26_macros::Aoc26Day;

use super::logic::{solve_part_one, solve_part_two};
use super::model::WaypointColor;
use super::parsing::parse_input;

#[derive(Default, Aoc26Day)]
pub struct Day02 {
    program: Vec<WaypointColor>,
}

impl Aoc26Solution for Day02 {
    fn parse_input(&mut self, input: String) {
        self.program = parse_input(&input);
    }

    fn solve_part_one(&mut self) -> Option<String> {
        Some(solve_part_one(&self.program))
    }

    fn solve_part_two(&mut self) -> Option<String> {
        Some(solve_part_two(&self.program))
    }
}
