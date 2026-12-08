use super::model::{Microwave, MicrowaveButton};
use rapidhash::{HashMapExt, HashSetExt, RapidHashMap, RapidHashSet};
use std::collections::VecDeque;
use std::fmt::format;

const PART_ONE_PRESSES: usize = 3;
const PART_TWO_LENGTH: usize = 4;

pub(super) fn solve_part_one(microwave: &Microwave) -> String {
    let mut cache: RapidHashMap<u32, usize> = RapidHashMap::with_capacity(10_usize.pow(PART_ONE_PRESSES as u32));

    part_one_solver(&microwave.buttons, 0, &mut cache, 0);

    cache.keys().sum::<u32>().to_string()
}

fn part_one_solver(buttons: &[MicrowaveButton], value: u32, cache: &mut RapidHashMap<u32, usize>, depth: usize) {
    // Register value
    cache.insert(value, depth);

    if depth >= PART_ONE_PRESSES {
        return;
    }
    if let Some(d) = cache.get(&value)
        && *d < depth
    {
        return;
    }

    // Compute next values
    for button in buttons {
        let new: u32 = apply_button(button, value);
        part_one_solver(buttons, new, cache, depth + 1);
    }
}

pub(super) fn solve_part_two(microwave: &Microwave) -> String {
    let mut cache: RapidHashSet<u32> = RapidHashSet::with_capacity(10_usize.pow(PART_TWO_LENGTH as u32));
    let max_value: u32 = 10_u32.pow(PART_TWO_LENGTH as u32);

    let mut queue: VecDeque<u32> = VecDeque::new();
    queue.push_back(0);

    while let Some(value) = queue.pop_front() {
        if value >= max_value {
            continue;
        }
        if cache.contains(&value) {
            continue;
        }

        // Register value
        cache.insert(value);

        // Compute next values
        for button in &microwave.buttons {
            let new: u32 = apply_button(button, value);
            queue.push_back(new);
        }
    }

    cache.into_iter().sum::<u32>().to_string()
}

// Tools

fn apply_button(button: &MicrowaveButton, value: u32) -> u32 {
    match button {
        MicrowaveButton::Append(v) => value * 10 + v,
        MicrowaveButton::Multiply(v) => value * v,
        MicrowaveButton::Divide(v) => value / v,
        MicrowaveButton::Replace(before, after) => format!("{value}")
            .replace(before, after)
            .parse()
            .unwrap_or_else(|_| panic!("Failed to replace {before} by {after} in '{value}'")),
        MicrowaveButton::Octal => format!("{value:o}")
            .parse()
            .unwrap_or_else(|_| panic!("Failed during octal conversion of '{value}'")),
        MicrowaveButton::Remove => value / 10,
    }
}
