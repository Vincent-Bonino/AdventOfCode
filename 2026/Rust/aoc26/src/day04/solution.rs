use aoc26_macros::Aoc26Day;

use crate::prelude::*;

use super::logic::{solve_part_one, solve_part_two};
use super::model::BarcodeColor;
use super::parsing::parse_input;

#[derive(Default, Aoc26Day)]
pub struct Day04 {
    barcodes: Vec<Vec<BarcodeColor>>,
}

impl Aoc26Solution for Day04 {
    fn parse_input(&mut self, input: String) {
        self.barcodes = parse_input(&input)
    }

    fn solve_part_one(&mut self) -> Option<String> {
        Some(solve_part_one(&self.barcodes))
    }

    fn solve_part_two(&mut self) -> Option<String> {
        Some(solve_part_two(&self.barcodes))
    }
}
