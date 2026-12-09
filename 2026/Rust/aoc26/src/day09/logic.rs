use rapidhash::{HashSetExt, RapidHashSet};

use crate::coord;
use crate::prelude::*;

use super::model::Tile09;

pub(super) fn solve_part_one(grid: &Grid<Tile09>) -> String {
    let mut grid: Grid<Tile09> = grid.clone();

    let mut current: RapidHashSet<Coordinates>;
    let mut next: RapidHashSet<Coordinates> = RapidHashSet::with_capacity(grid.rows * grid.cols);

    // Initialise with unknown tiles
    current = grid
        .iter()
        .coord_enumerate()
        .filter_map(|(coord, tile)| {
            if matches!(tile, Tile09::Damaged) {
                Some(coord)
            } else {
                None
            }
        })
        .collect();

    while current.len() > 0 {
        for curr in &current {
            if !matches!(grid.get_ref(curr), Some(Tile09::Damaged)) {
                continue;
            }

            if let Some(new_tile) = from_neighbours(&grid, curr) {
                // println!("Changing {curr}");
                grid.replace(curr, new_tile);
                next.extend(curr.neighbours4());

                // grid.show();
            }
        }

        // Swap
        current.clear();
        (current, next) = (next, current)
    }

    // grid.show();
    compute_print_time(&grid).to_string()
}

// Tools

#[rustfmt::skip]
fn from_neighbours(
    grid: &Grid<Tile09>,
    position: &Coordinates,
) -> Option<Tile09> {
    let north: Option<&Tile09> = grid.get_ref(&position.step(&Direction::N));
    let south: Option<&Tile09> = grid.get_ref(&position.step(&Direction::S));
    let east: Option<&Tile09> = grid.get_ref(&position.step(&Direction::E));
    let west: Option<&Tile09> = grid.get_ref(&position.step(&Direction::W));

    // None means "out of bound" so no connection is possible
    let can_north_connect: Option<bool> = if north.is_some() { north.unwrap().connect_when_at(&Direction::N)} else { Some(false) };
    let can_south_connect: Option<bool> = if south.is_some() { south.unwrap().connect_when_at(&Direction::S)} else { Some(false) };
    let can_east_connect: Option<bool> = if east.is_some() { east.unwrap().connect_when_at(&Direction::E)} else { Some(false) };
    let can_west_connect: Option<bool> = if west.is_some() { west.unwrap().connect_when_at(&Direction::W)} else { Some(false) };

    let connectivity: [(Direction, Option<bool>); 4] = [
        (Direction::N, can_north_connect),
        (Direction::S, can_south_connect),
        (Direction::E, can_east_connect),
        (Direction::W, can_west_connect),
    ];

    let available_directions: Vec<(Direction, bool)> = connectivity
        .iter()
        .filter_map(|(dir, val)| {
            if let Some(v) = val {
                Some((*dir, *v))
            } else {
                None
            }
        })
        .collect();

    // Not enough data
    if available_directions.len() < 2 {
        return None;
    }

    // Direct connections
    let available_links: Vec<&(Direction, bool)> = available_directions.iter().filter(|(_, val)| *val).collect();
    if available_links.len() == 2 {
        return Some(Tile09::from_two_connections(&available_links[0].0, &available_links[1].0));
    }

    // Indirect connections
    let blocked_links: Vec<&(Direction, bool)> = available_directions.iter().filter(|(_, val)| !*val).collect();
    if blocked_links.len() == 2 {
        return Some(Tile09::from_two_blocked(&blocked_links[0].0, &blocked_links[1].0));
    }

    None
}

fn compute_print_time(grid: &Grid<Tile09>) -> u64 {
    grid.iter()
        .coord_enumerate()
        .map(|(coord, tile)| tile.print_time() * compute_position_factor(&coord))
        .sum()
}

fn compute_position_factor(coordinates: &Coordinates) -> u64 {
    1 + coordinates.x as u64 * 1 + coordinates.y as u64 * 1000
}
