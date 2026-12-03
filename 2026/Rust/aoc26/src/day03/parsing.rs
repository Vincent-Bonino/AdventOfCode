use itertools::Itertools;
use rapidhash::RapidHashSet;

use crate::coord;
use crate::prelude::*;

use super::model::ForestMap;

const TREE: char = '#';

pub(super) fn parse_input(input: &str) -> ForestMap {
    let trees: RapidHashSet<Coordinates> = input
        .lines()
        .enumerate()
        .flat_map(|(j, line)| {
            line.chars()
                .enumerate()
                .filter_map(move |(i, char)| if char == TREE { Some(coord!(i, j)) } else { None })
        })
        .collect();

    ForestMap::new(trees)
}
