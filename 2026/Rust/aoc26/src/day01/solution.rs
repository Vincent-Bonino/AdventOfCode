use aoc26_macros::Aoc26Day;

use crate::prelude::*;

use super::logic::solve_both_parts;
use super::parsing::parse_input;

#[derive(Default, Aoc26Day)]
pub struct Day01 {
    values: Vec<u32>,

    part1: String,
    part2: String,
}

impl Aoc26Solution for Day01 {
    fn parse_input(&mut self, input: String) {
        self.values = parse_input(&input);
    }

    fn solve_part_one(&mut self) -> Option<String> {
        (self.part1, self.part2) = solve_both_parts(&self.values);
        Some(self.part1.clone())
    }

    fn solve_part_two(&mut self) -> Option<String> {
        Some(self.part2.clone())
    }
}
