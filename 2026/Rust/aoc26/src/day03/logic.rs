use itertools::Itertools;

use crate::coord;
use crate::prelude::*;

use super::model::ForestMap;

pub(super) fn solve_part_one(forest_map: &ForestMap) -> String {
    let mut squares_count: usize = 0;

    for tree_coord in &forest_map.trees {
        let same_x_distances: Vec<DeltaIntType> = forest_map
            .get_trees_on_same_x(tree_coord)
            .map(|other| other.manhattan_distance_to(tree_coord))
            .collect();
        let same_y_distances: Vec<DeltaIntType> = forest_map
            .get_trees_on_same_y(tree_coord)
            .map(|other| other.manhattan_distance_to(tree_coord))
            .collect();

        for dist in same_x_distances {
            if same_y_distances.contains(&dist) {
                let fourth_tree_coords: Coordinates = coord![tree_coord.x + dist, tree_coord.y + dist];
                if forest_map.trees.contains(&fourth_tree_coords) {
                    squares_count += 1;
                }
            }
        }
    }

    squares_count.to_string()
}

pub(super) fn solve_part_two(forest_map: &ForestMap) -> String {
    let mut square_count: usize = 0;

    let sorted_trees: Vec<&Coordinates> = forest_map.trees.iter().sorted().collect();

    for corner1_index in 0..sorted_trees.len() {
        let corner1: &Coordinates = sorted_trees[corner1_index];

        for corner2 in sorted_trees.iter().skip(corner1_index + 1) {
            // Find other corners

            let delta = corner2.get_delta(corner1);

            let corner3 = *corner1 + coord!(delta.1, -delta.0);
            if !forest_map.trees.contains(&corner3) {
                continue;
            };

            let corner4 = corner3 + delta;
            if !forest_map.trees.contains(&corner4) {
                continue;
            };

            square_count += 1;
        }
    }

    (square_count / 2).to_string()
}
