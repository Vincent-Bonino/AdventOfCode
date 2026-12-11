use itertools::Itertools;
use rapidhash::{HashSetExt, RapidHashSet};

use super::model::{Operation, Range};

const TARGET: i64 = 2026;

pub(super) fn solve_part_one(operations: &[Operation]) -> String {
    let mut accumulator: i64 = TARGET;

    for op in operations {
        op.run(&mut accumulator);
    }

    accumulator.to_string()
}

pub(super) fn solve_part_two(operations: &[Operation]) -> String {
    let mut possibilities: Vec<Range> = vec![Range::single(TARGET)];

    for op in operations.iter().rev() {
        let new_possibilities: Vec<Range> = op.reverse_ranges(&possibilities);
        possibilities = merge_ranges(&new_possibilities);
    }

    possibilities.iter().map(|range| range.len()).sum::<i64>().to_string()
}

// Tools

pub fn merge_ranges(ranges: &[Range]) -> Vec<Range> {
    let mut result: Vec<Range> = Vec::with_capacity(ranges.len());

    let sorted_ranges: Vec<Range> = ranges.iter().cloned().sorted().collect();
    let mut current_range = sorted_ranges[0];

    for r in sorted_ranges.into_iter().skip(1) {
        if !current_range.try_merge_with(&r) {
            result.push(current_range);
            current_range = r;
        }
    }

    // Do not forget to push the last one
    result.push(current_range);

    result
}
