use rapidhash::{HashMapExt, HashSetExt, RapidHashMap, RapidHashSet};

use crate::coord;
use crate::prelude::{CoordIntType, Coordinates};

use super::model::LightGrid;

const CORNER_COUNT: usize = 4;

/// Start from each corner and meet at the center
pub(super) fn solve_part_one(grid: &LightGrid) -> String {
    // let mut seen: Vec<RapidHashSet<u32>> = Vec::with_capacity(CORNER_COUNT);
    let mut seen: RapidHashMap<u32, usize> = RapidHashMap::with_capacity(grid.nb_lights);
    let mut current: Vec<Vec<u32>> = Vec::with_capacity(CORNER_COUNT);
    let mut next: Vec<Vec<u32>> = Vec::with_capacity(CORNER_COUNT);

    for i in 0..CORNER_COUNT {
        // seen.push(RapidHashSet::with_capacity(grid.nb_lights / 2));
        current.push(Vec::with_capacity(2 * grid.size));
        next.push(Vec::with_capacity(2 * grid.size));

        current[i].push(grid.corners[i]);
    }

    fn is_seen(cache: &RapidHashMap<u32, usize>, light: &u32, corner_index: &usize) -> bool {
        if let Some(val) = cache.get(light)
            && val & 1 << corner_index != 0
        {
            return true;
        }
        false
    }

    fn set_seen(cache: &mut RapidHashMap<u32, usize>, light: u32, corner_index: usize) {
        cache
            .entry(light)
            .and_modify(|v| *v |= 1 << corner_index)
            .or_insert(1 << corner_index);
    }

    // Flood the graph for (size - 1) steps ...
    for _ in 0..grid.size {
        // ... from each corner
        for corner_index in 0..CORNER_COUNT {
            while let Some(curr) = current[corner_index].pop() {
                if is_seen(&seen, &curr, &corner_index) {
                    continue;
                }

                next[corner_index].extend(grid.graph[&curr].iter().filter(|n| !is_seen(&seen, n, &corner_index)));
                set_seen(&mut seen, curr, corner_index)
            }
        }

        // Swap
        (current, next) = (next, current);
    }

    let res: Vec<u32> = seen
        .into_iter()
        .filter_map(|(k, v)| {
            if v == (2_usize.pow(CORNER_COUNT as u32) - 1) {
                Some(k)
            } else {
                None
            }
        })
        .collect();

    // Return the unique value
    assert_eq!(1, res.len());
    res.first().unwrap().to_string()
}

// Part 2

const WANTED_LIGHT_POSITION: u32 = 2026;
const LIGHT_1_POSITION: (CoordIntType, CoordIntType) = (47, 30);
const LIGHT_2_POSITION: (CoordIntType, CoordIntType) = (29, 59);
const LIGHT_3_POSITION: (CoordIntType, CoordIntType) = (56, 35);

pub(super) fn solve_part_two(grid: &LightGrid) -> String {
    let map: RapidHashMap<u32, Coordinates> = map_lights_to_coordinates(grid);

    let target1: Coordinates = LIGHT_1_POSITION.into();
    let target2: Coordinates = LIGHT_2_POSITION.into();
    let target3: Coordinates = LIGHT_3_POSITION.into();

    // Try all combination of mirroring and rotations, to find one that matches the constraints
    for rev_x in [true, false] {
        for rev_y in [true, false] {
            for swap in [true, false] {
                let shift1 = compute_shift(&target1, &map[&1], rev_x, rev_y, swap);
                let shift2 = compute_shift(&target2, &map[&2], rev_x, rev_y, swap);
                let shift3 = compute_shift(&target3, &map[&3], rev_x, rev_y, swap);

                if shift1 == shift2 && shift2 == shift3 {
                    let base_position: Coordinates = map[&WANTED_LIGHT_POSITION];
                    let moved_position: Coordinates = compute_new_position(&base_position, rev_x, rev_y, swap);

                    let shifted_position: Coordinates = moved_position + shift1;
                    return format!("{},{}", shifted_position.x, shifted_position.y);
                }
            }
        }
    }

    // panic!("Unable to find a solution");
    "xxx".into()
}

/// Find to axis in the grid (starting for a random corner)
fn find_two_axis(grid: &LightGrid) -> (Vec<u32>, Vec<u32>) {
    let mut seen: RapidHashMap<u32, Vec<u32>> = RapidHashMap::with_capacity(grid.nb_lights / 2);
    let mut current: Vec<(u32, u32)> = Vec::with_capacity(2 * grid.size);
    let mut next: Vec<(u32, u32)> = Vec::with_capacity(2 * grid.size);

    let start: u32 = grid.corners[0];
    current.push((start, start));

    for _ in 0..grid.size {
        while let Some((prev, curr)) = current.pop() {
            if seen.contains_key(&curr) {
                continue;
            }

            next.extend(
                grid.graph[&curr]
                    .iter()
                    .filter_map(|n| if !seen.contains_key(n) { Some((curr, *n)) } else { None }),
            );

            // Build path
            let mut path: Vec<u32> = if curr != start { seen[&prev].clone() } else { Vec::new() };
            path.push(curr);

            seen.insert(curr, path);
        }

        // Swap
        (current, next) = (next, current);
    }

    // Arbitrary dispatched for now
    let mut x_axis: Option<Vec<u32>> = None;
    let mut y_axis: Option<Vec<u32>> = None;

    for corner in &grid.corners[1..] {
        if x_axis.is_none() {
            x_axis = seen.remove(corner);
        } else if y_axis.is_none() {
            y_axis = seen.remove(corner);
        } else {
            break;
        }
    }

    (x_axis.unwrap(), y_axis.unwrap())
}

/// Map each light to a local coordinates system
fn map_lights_to_coordinates(grid: &LightGrid) -> RapidHashMap<u32, Coordinates> {
    let mut coordinates: RapidHashMap<u32, (Option<usize>, Option<usize>)> =
        RapidHashMap::with_capacity(grid.nb_lights);

    let mut current_x: Vec<u32>;
    let mut current_y: Vec<u32>;
    (current_x, current_y) = find_two_axis(grid);
    let mut next_x: Vec<u32> = Vec::with_capacity(grid.size);
    let mut next_y: Vec<u32> = Vec::with_capacity(grid.size);

    fn has_x(coordinates: &RapidHashMap<u32, (Option<usize>, Option<usize>)>, light: &u32) -> bool {
        matches!(coordinates.get(light), Some((Some(_), _)))
    }
    fn has_y(coordinates: &RapidHashMap<u32, (Option<usize>, Option<usize>)>, light: &u32) -> bool {
        matches!(coordinates.get(light), Some((_, Some(_))))
    }

    fn set_x(coordinates: &mut RapidHashMap<u32, (Option<usize>, Option<usize>)>, light: &u32, x: usize) {
        let previous_value = coordinates.remove(light);
        coordinates.insert(
            *light,
            match previous_value {
                None => (Some(x), None),
                Some((None, y)) => (Some(x), y),
                _ => unreachable!("Attempting to override X"),
            },
        );
    }
    fn set_y(coordinates: &mut RapidHashMap<u32, (Option<usize>, Option<usize>)>, light: &u32, y: usize) {
        let previous_value = coordinates.remove(light);
        coordinates.insert(
            *light,
            match previous_value {
                None => (None, Some(y)),
                Some((x, None)) => (x, Some(y)),
                _ => unreachable!("Attempting to override Y"),
            },
        );
    }

    for current_value in 0..grid.size {
        // Set values
        for curr in &current_x {
            set_x(&mut coordinates, curr, current_value);
        }
        for curr in &current_y {
            set_y(&mut coordinates, curr, current_value);
        }

        // Build next
        while let Some(curr) = current_x.pop() {
            next_x.extend(grid.graph[&curr].iter().filter(|v| !has_x(&coordinates, v)));
        }
        while let Some(curr) = current_y.pop() {
            next_y.extend(grid.graph[&curr].iter().filter(|v| !has_y(&coordinates, v)));
        }

        // Swap
        (current_x, next_x) = (next_x, current_x);
        (current_y, next_y) = (next_y, current_y);
    }

    coordinates
        .into_iter()
        .map(|(light, (x, y))| (light, coord!(x.unwrap(), y.unwrap())))
        .collect()
}

fn compute_new_position(position: &Coordinates, reverse_x: bool, reverse_y: bool, swap_x_y: bool) -> Coordinates {
    let x_mult: CoordIntType = if reverse_x { -1 } else { 1 };
    let y_mult: CoordIntType = if reverse_y { -1 } else { 1 };

    let x: CoordIntType;
    let y: CoordIntType;

    if swap_x_y {
        x = x_mult * position.y;
        y = y_mult * position.x;
    } else {
        x = x_mult * position.x;
        y = y_mult * position.y;
    }

    coord!(x, y)
}

fn compute_shift(
    target_position: &Coordinates,
    current_position: &Coordinates,
    reverse_x: bool,
    reverse_y: bool,
    swap_x_y: bool,
) -> Coordinates {
    let moved_position: Coordinates = compute_new_position(current_position, reverse_x, reverse_y, swap_x_y);

    coord!(
        target_position.x - moved_position.x,
        target_position.y - moved_position.y
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compute_new_position() {
        assert_eq!(compute_new_position(&coord!(1, 2), false, false, false), coord!(1, 2));
        assert_eq!(compute_new_position(&coord!(1, 2), true, false, false), coord!(-1, 2));
        assert_eq!(compute_new_position(&coord!(1, 2), false, true, false), coord!(1, -2));
        assert_eq!(compute_new_position(&coord!(1, 2), false, false, true), coord!(2, 1));
        assert_eq!(compute_new_position(&coord!(1, 2), true, true, true), coord!(-2, -1));
    }

    #[test]
    fn test_compute_shift() {
        assert_eq!(
            compute_shift(&coord!(9, 8), &coord!(1, 2), false, false, false),
            coord!(8, 6)
        );
        assert_eq!(
            compute_shift(&coord!(9, 8), &coord!(1, 2), true, false, false),
            coord!(10, 6)
        );
        assert_eq!(
            compute_shift(&coord!(9, 8), &coord!(1, 2), false, true, false),
            coord!(8, 10)
        );
        assert_eq!(
            compute_shift(&coord!(9, 8), &coord!(1, 2), false, false, true),
            coord!(7, 7)
        );
        assert_eq!(
            compute_shift(&coord!(9, 8), &coord!(1, 2), true, true, true),
            coord!(11, 9)
        );
    }
}
