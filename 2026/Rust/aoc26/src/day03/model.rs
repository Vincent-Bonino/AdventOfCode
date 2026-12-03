use std::collections::{HashMap, HashSet};

use rapidhash::RapidHashSet;

use crate::prelude::*;

#[derive(Default)]
pub(super) struct ForestMap {
    pub trees: RapidHashSet<Coordinates>,

    by_x: HashMap<CoordIntType, Vec<Coordinates>>,
    by_y: HashMap<CoordIntType, Vec<Coordinates>>,

    empty: Vec<Coordinates>,
}

impl ForestMap {
    pub fn new(trees: RapidHashSet<Coordinates>) -> Self {
        let size: usize = trees.len();
        let mut by_x: HashMap<CoordIntType, Vec<Coordinates>> = HashMap::with_capacity(size);
        let mut by_y: HashMap<CoordIntType, Vec<Coordinates>> = HashMap::with_capacity(size);

        for tree in &trees {
            by_x.entry(tree.x).or_insert(Vec::with_capacity(size)).push(*tree);
            by_y.entry(tree.y).or_insert(Vec::with_capacity(size)).push(*tree);
        }

        Self {
            trees,
            by_x,
            by_y,
            empty: Vec::new(),
        }
    }

    /// Return trees on the same row (only after)
    pub fn get_trees_on_same_x(&self, tree: &Coordinates) -> impl Iterator<Item = &Coordinates> {
        self.by_x
            .get(&tree.x)
            .unwrap_or(&self.empty)
            .iter()
            .filter(|t| t.y > tree.y)
    }

    /// Return trees on the same column (only after)
    pub fn get_trees_on_same_y(&self, tree: &Coordinates) -> impl Iterator<Item = &Coordinates> {
        self.by_y
            .get(&tree.y)
            .unwrap_or(&self.empty)
            .iter()
            .filter(|t| t.x > tree.x)
    }
}
