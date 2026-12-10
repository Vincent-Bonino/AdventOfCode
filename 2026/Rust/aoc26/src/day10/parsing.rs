use nom::IResult;
use nom::error::ErrorKind;

use crate::prelude::Grid;

use super::model::{Region, Tile10};

pub(super) fn parse_input(input: &str) -> Vec<Region> {
    input.split("\r\n\r\n").map(parse_region).collect()
}

fn parse_region(input: &str) -> Region {
    let (grid, markers) = Grid::from_str_with_marker_list(input, &['@', 'S']).unwrap();

    Region::new(
        grid,
        markers.get(&'@').unwrap().clone(),
        markers.get(&'S').unwrap().clone(),
    )
}
