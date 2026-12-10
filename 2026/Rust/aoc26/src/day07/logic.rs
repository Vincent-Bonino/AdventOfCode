use rapidhash::{HashMapExt, RapidHashMap};

use crate::prelude::Coordinates;

use super::model::PositionInstruction;

const PART_ONE_TARGET: &str = "SHOVEL";
const PART_TWO_TARGET: &str = "X";

pub(super) fn solve_part_one(instructions: &RapidHashMap<String, PositionInstruction>) -> String {
    let mut cache: RapidHashMap<&str, Coordinates> = RapidHashMap::with_capacity(instructions.len());

    let result: Coordinates = compute_position(instructions, PART_ONE_TARGET, &mut cache);
    format!("{},{}", result.x, result.y)
}

pub(super) fn solve_part_two(instructions: &RapidHashMap<String, PositionInstruction>) -> String {
    let mut cache: RapidHashMap<&str, Coordinates> = RapidHashMap::with_capacity(instructions.len());

    // let extended_instructions: RapidHashMap<String, PositionInstruction> = instructions
    //     .iter()
    //     // TODO: invert from ?
    //     // TODO: split between to froms ?
    //     .flat_map(|(loc, instruction)| {
    //         match instruction {
    //             PositionInstruction::At(_) => { vec![instruction] }
    //             PositionInstruction::From(reference, delta) => {
    //             }
    //             PositionInstruction::Between(_, _) => {
    //
    //             }
    //         }
    //     })
    //     .collect();

    let result: Coordinates = compute_position(instructions, PART_TWO_TARGET, &mut cache);
    format!("{},{}", result.x, result.y)
}

fn compute_position(
    instructions: &RapidHashMap<String, PositionInstruction>,
    target: &str,
    cache: &mut RapidHashMap<&str, Coordinates>,
) -> Coordinates {
    match instructions.get(target).unwrap() {
        PositionInstruction::At(position) => *position,
        PositionInstruction::From(reference, delta) => compute_position(instructions, &reference, cache) + *delta,
        PositionInstruction::Between(lhs, rhs) => {
            let lhs_pos: Coordinates = compute_position(instructions, lhs, cache);
            let rhs_pos: Coordinates = compute_position(instructions, rhs, cache);

            (lhs_pos + rhs_pos) / 2
        }
    }
}
