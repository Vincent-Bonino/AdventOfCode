use aoc26_macros::AocTileEnum;

use crate::prelude::{Coordinates, Grid};

pub(super) struct Region {
    pub grid: Grid<Tile10>,
    pub robot_positions: Vec<Coordinates>,
    pub shelter_positions: Vec<Coordinates>,
}

#[derive(AocTileEnum, Default, Eq, PartialEq)]
pub(super) enum Tile10 {
    #[default]
    #[chr = '.']
    Path,
    #[chr = '#']
    Crystal,
    // #[chr = 'S']
    // Shelters,
}

impl Region {
    pub fn new(grid: Grid<Tile10>, robot_positions: Vec<Coordinates>, shelter_positions: Vec<Coordinates>) -> Self {
        Self {
            grid,
            robot_positions,
            shelter_positions,
        }
    }
}
