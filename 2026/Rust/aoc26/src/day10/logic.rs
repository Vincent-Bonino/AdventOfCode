use std::collections::BinaryHeap;

use rapidhash::{HashMapExt, RapidHashMap};

use crate::prelude::{Coordinates, display_coords_list};

use super::model::Region;
use super::part_one::dijkstra;
use super::part_two::custom_astar;

pub(super) fn solve_part_one(regions: &[Region]) -> String {
    let mut result: u64 = 1;

    for region in regions {
        let mut region_result: u64 = 0;
        for start in &region.robot_positions {
            let moves: u64 = dijkstra(&region.grid, start, &region.shelter_positions);
            region_result += moves;
        }

        result *= region_result;
    }

    result.to_string()
}

pub(super) fn solve_part_two(regions: &[Region]) -> String {
    let mut result: u64 = 1;

    for region in regions {
        let moves: u64 = custom_astar(&region.grid, &region.robot_positions, &region.shelter_positions);
        result *= moves;
    }

    result.to_string()
}
