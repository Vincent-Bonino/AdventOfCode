use crate::tools::types::CoordIntType;
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};
use std::hash::Hash;

use itertools::Itertools;
use rapidhash::{HashMapExt, RapidHashMap};

use crate::coord;
use crate::prelude::*;

use super::model::Tile10;

#[derive(Copy, Clone, Eq, PartialEq)]
struct State {
    pub position: Coordinates,
    pub cost: u64,
}

// The priority queue depends on `Ord`.
// Explicitly implement the trait so the queue becomes a min-heap
// instead of a max-heap.
impl Ord for State {
    fn cmp(&self, other: &Self) -> Ordering {
        // Notice that we flip the ordering on costs.
        // In case of a tie we compare positions - this step is necessary
        // to make implementations of `PartialEq` and `Ord` consistent.
        other.cost.cmp(&self.cost)
    }
}

// `PartialOrd` needs to be implemented as well.
impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub(super) fn dijkstra(grid: &Grid<Tile10>, starting_position: &Coordinates, end_positions: &[Coordinates]) -> u64 {
    let mut graph: RapidHashMap<Coordinates, Vec<Coordinates>> = RapidHashMap::new();

    // Before anything else, build edges of the graph
    for (coord, tile) in grid.iter().coord_enumerate() {
        if *tile == Tile10::Crystal {
            continue;
        }

        let mut neighbours: Vec<Coordinates> = Vec::with_capacity(4);
        for neighb in coord.neighbours4() {
            if let Some(Tile10::Path) = grid.get_ref(&neighb) {
                neighbours.push(neighb);
            }
        }
        graph.insert(coord, neighbours);
    }

    // --- Initialize values for the algorithm ---

    // Current shortest distance from start
    let mut distances: RapidHashMap<Coordinates, u64> = RapidHashMap::new();
    for key in graph.keys() {
        distances.insert(*key, u64::MAX);
    }

    // Nodes to progress to
    let mut queue: BinaryHeap<State> = BinaryHeap::new();

    // Add start position, with distance = zero
    distances.insert(*starting_position, 0);
    queue.push(State {
        position: *starting_position,
        cost: 0,
    });

    // --- Run Dijkstra algorithm ---

    while let Some(State { position, cost }) = queue.pop() {
        // Discard worse paths
        if cost > *distances.get(&position).unwrap() {
            continue;
        }

        // Step forward
        for new_position in position.neighbours4() {
            match grid.get_ref(&new_position) {
                None => continue,
                Some(Tile10::Crystal) => continue,
                Some(Tile10::Path) => {}
            }

            if graph.get(&position).unwrap().contains(&new_position) {
                let new_cost: u64 = cost + 1;

                let next: State = State {
                    position: new_position,
                    cost: new_cost,
                };

                if next.cost < *distances.get(&next.position).unwrap() {
                    queue.push(next);

                    // Update with the new (better) path
                    distances.insert(next.position, next.cost);
                }
            }
        }
    }

    *end_positions.iter().filter_map(|c| distances.get(c)).min().unwrap()
}
