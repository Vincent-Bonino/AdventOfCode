use itertools::Itertools;
use std::collections::{BinaryHeap, HashMap, VecDeque};

pub(super) fn solve_both_parts(input: &[u32]) -> (String, String) {
    let mut counts: HashMap<u32, usize> = HashMap::with_capacity(input.len() / 2);

    // Count how many times each ID is found
    for elem in input {
        counts.entry(*elem).and_modify(|v| *v += 1).or_insert(1);
    }

    let mut sorted_counts: VecDeque<(usize, u32)> =
        counts.into_iter().map(|(id, count)| (count, id)).sorted().collect();

    let mut result1: u32 = 1;
    let mut result2: u32 = 1;

    for _ in 0..3 {
        result1 *= sorted_counts.pop_back().unwrap().1;
        result2 *= sorted_counts.pop_front().unwrap().1;
    }

    (result1.to_string(), result2.to_string())
}
