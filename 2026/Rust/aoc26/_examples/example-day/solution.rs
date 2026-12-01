use aoc25_macros::Aoc25Day;

use aoc25::prelude::*;

use crate::model::Tile00;

#[derive(Default, Aoc25Day)]
/// Example solution.
pub struct Day00 {
    grid: Grid<Tile00>,
}

impl Aoc25Solution for Day00 {
    fn parse_input(&mut self, input: String) {
        let (grid, markers) = Grid::from_str_with_markers(&input, &['E', 'S']).unwrap();
        display_coords_hashmap(&markers);
        self.grid = grid;
    }

    fn solve_part_one(&mut self) -> Option<String> {
        let mut cities: usize = 0;

        for (coord, tile) in self.grid.iter().coord_enumerate() {
            if let Tile00::Sign(city) = tile {
                println!("Found city '{}' at {}", city, coord);
                cities += 1;
            }
        }

        Some(cities.to_string())
    }
}
