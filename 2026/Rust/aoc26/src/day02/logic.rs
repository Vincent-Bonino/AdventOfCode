use itertools::Itertools;
use std::collections::HashMap;

use super::model::WaypointColor;

const STARTING_COLOR: WaypointColor = WaypointColor::Red;

pub(super) fn solve_part_one(program: &[WaypointColor]) -> String {
    std::iter::once(&WaypointColor::Red)
        .chain(program)
        .tuple_windows::<(_, _)>()
        .fold(0, |acc, (prev, next)| acc + prev.get_distance_to(next))
        .to_string()
}

pub(super) fn solve_part_two(program: &[WaypointColor]) -> String {
    let mut counts: HashMap<WaypointColor, usize> = HashMap::with_capacity(WaypointColor::COUNT as usize);

    // Count how many times each color is found
    for elem in program {
        counts.entry(*elem).and_modify(|v| *v += 1).or_insert(1);
    }

    let total: i32 = get_color_by_priority()
        .into_iter()
        .fold((0, STARTING_COLOR), |(accum, last_color), color| {
            let count: i32 = *counts.get(&color).unwrap_or(&0) as i32;

            if count == 0 {
                (accum, last_color)
            } else {
                (
                    accum + WaypointColor::COUNT * (count - 1) + last_color.get_distance_to(&color),
                    color,
                )
            }
        })
        .0;

    total.to_string()
}

fn get_color_by_priority() -> Vec<WaypointColor> {
    vec![
        WaypointColor::Red,
        WaypointColor::Violet,
        WaypointColor::Blue,
        WaypointColor::Green,
        WaypointColor::Yellow,
        WaypointColor::Orange,
    ]
}
