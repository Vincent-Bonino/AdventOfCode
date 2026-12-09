use std::str::FromStr;

use crate::prelude::Grid;

use super::model::Tile09;

pub(super) fn parse_input(input: &str) -> Grid<Tile09> {
    Grid::from_str(input).unwrap()
}
