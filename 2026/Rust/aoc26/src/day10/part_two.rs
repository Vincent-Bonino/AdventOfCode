use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};
use std::hash::{Hash, Hasher};

use itertools::Itertools;
use rapidhash::fast::RapidHasher;
use rapidhash::{HashMapExt, HashSetExt, RapidHashMap, RapidHashSet};

use crate::coord;
use crate::prelude::*;

use super::model::Tile10;

#[derive(Clone, Eq, PartialEq, Hash)]
struct State {
    pub positions: Vec<Coordinates>,
    pub g: u64,
    pub f: u64,
}

impl State {
    pub fn new(positions: Vec<Coordinates>, g: u64, target: &[Coordinates]) -> Self {
        let f: u64 = g + h(&positions, target);
        Self { positions, g, f }
    }
}

// The priority queue depends on `Ord`.
// Explicitly implement the trait so the queue becomes a min-heap
// instead of a max-heap.
impl Ord for State {
    fn cmp(&self, other: &Self) -> Ordering {
        // Notice that we flip the ordering on costs.
        // In case of a tie we compare positions - this step is necessary
        // to make implementations of `PartialEq` and `Ord` consistent.
        other.f.cmp(&self.f)
    }
}

// `PartialOrd` needs to be implemented as well.
impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub(super) fn custom_astar(
    grid: &Grid<Tile10>,
    starting_positions: &[Coordinates],
    end_positions: &[Coordinates],
) -> u64 {
    let starting_positions: Vec<Coordinates> = Vec::from(starting_positions);
    let end_positions: Vec<Coordinates> = Vec::from(end_positions);

    // --- Initialize values for the algorithm ---

    let mut distances: RapidHashMap<u64, u64> = RapidHashMap::new();
    let mut queue: BinaryHeap<State> = BinaryHeap::new();
    let mut before: RapidHashMap<u64, (Direction, Vec<Coordinates>)> = RapidHashMap::new();

    // Add start position, with distance = zero
    distances.insert(vec_to_key(&starting_positions), 0);
    queue.push(State::new(starting_positions, 0, &end_positions));

    // --- Run A-star algorithm ---

    while let Some(current_state) = queue.pop() {
        // Reached the exit
        if current_state.positions == end_positions {
            break;
        }

        let known_g: u64 = *distances
            .entry(vec_to_key(&current_state.positions))
            .or_insert(current_state.g);
        if current_state.g > known_g {
            continue;
        }

        // Step forward
        for (dir, new_positions) in get_valid_steps(grid, &current_state.positions) {
            let new_g: u64 = current_state.g + 1;
            if new_g < *distances.entry(vec_to_key(&new_positions)).or_insert(u64::MAX) {
                // Update with the new (better) path
                before.insert(vec_to_key(&new_positions), (dir, current_state.positions.clone()));
                distances.insert(vec_to_key(&new_positions), new_g);
                queue.push(State::new(new_positions, new_g, &end_positions));
            }
        }
    }

    *distances.get(&vec_to_key(&end_positions)).unwrap()
}

// Tools

fn get_valid_steps(grid: &Grid<Tile10>, positions: &[Coordinates]) -> Vec<(Direction, Vec<Coordinates>)> {
    Direction::neighbours4()
        .into_iter()
        .filter_map(|direction| {
            let new_positions = positions
                .iter()
                .map(|pos| {
                    let new_pos: Coordinates = pos.step(&direction);
                    if let Some(Tile10::Path) = grid.get_ref(&new_pos) {
                        new_pos
                    } else {
                        *pos
                    }
                })
                .collect();
            if new_positions == positions {
                None
            } else {
                Some((direction, new_positions))
            }
        })
        .collect()
}

/// Just to prevent cloning Vecs to be HashMap keys
fn vec_to_key(value: &[Coordinates]) -> u64 {
    let mut hasher = RapidHasher::new(0);
    value.hash(&mut hasher);
    hasher.finish()
}

fn h(current: &[Coordinates], exit: &[Coordinates]) -> u64 {
    current
        .iter()
        .zip(exit)
        .map(|(c, e)| c.manhattan_distance_to(e) as u64)
        .max()
        .unwrap()
}
