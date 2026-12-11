use std::fmt::{Debug, Formatter};

use rapidhash::{HashSetExt, RapidHashSet};

/// Operation on the accumulator. Maybe have a condition.
pub(super) struct Operation {
    pub condition: Option<Condition>,
    pub instruction: Instruction,
}

/// Instruction modifying the accumulator.
pub(super) enum Instruction {
    Add(i64),
    Sub(i64),
}

/// Condition on the accumulator before executing an instruction.
pub(super) enum Condition {
    LessThan(i64),
    MoreThan(i64),
}

impl Operation {
    pub fn run(&self, acc: &mut i64) {
        if !self.match_condition(acc) {
            return;
        }

        self.instruction.run(acc)
    }

    // Part two

    pub fn reverse_ranges(&self, accumulator_ranges: &[Range]) -> Vec<Range> {
        accumulator_ranges.iter().flat_map(|r| self.reverse_range(r)).collect()
    }

    fn reverse_range(&self, range: &Range) -> Vec<Range> {
        let mut previous_ranges: Vec<Range> = Vec::with_capacity(2);

        let range_not_matching: Option<Range> = self.get_non_matching_sub_range(range);
        if let Some(r) = range_not_matching {
            // Current operation would have been a noop on these values
            previous_ranges.push(r);
        }

        let raw_previous_range: Range = Range::from_unsorted(
            self.instruction.reverse(&range.lower),
            self.instruction.reverse(&range.upper),
        );
        let previous_range_matching: Option<Range> = self.get_matching_sub_range(&raw_previous_range);
        if let Some(r) = previous_range_matching {
            // Current operation would have operated
            previous_ranges.push(r);
        }

        previous_ranges
    }

    #[allow(unused)]
    fn reverse(&self, acc: &i64) -> Vec<i64> {
        let mut previous_accumulators: Vec<i64> = Vec::with_capacity(2);

        if !self.match_condition(acc) {
            // Current operation would have been a noop with acc as an input
            previous_accumulators.push(*acc);
        }

        let prev_acc: i64 = self.instruction.reverse(acc);
        if self.match_condition(&prev_acc) {
            // Current operation would have operated and give acc
            previous_accumulators.push(prev_acc);
        }

        previous_accumulators
    }

    fn match_condition(&self, acc: &i64) -> bool {
        match &self.condition {
            None => true,
            Some(cond) => cond.evaluate(acc),
        }
    }

    fn get_matching_sub_range(&self, range: &Range) -> Option<Range> {
        match &self.condition {
            None => Some(*range),
            Some(cond) => cond.get_matching_sub_range(range),
        }
    }

    fn get_non_matching_sub_range(&self, range: &Range) -> Option<Range> {
        match &self.condition {
            None => None,
            Some(cond) => cond.get_non_matching_sub_range(range),
        }
    }
}

impl Instruction {
    pub fn run(&self, acc: &mut i64) {
        match self {
            Instruction::Add(v) => *acc = *v + *acc,
            Instruction::Sub(v) => *acc = *v - *acc,
        }
    }

    // Part two

    pub fn reverse(&self, acc: &i64) -> i64 {
        match self {
            Instruction::Add(v) => *acc - *v,
            Instruction::Sub(v) => *v - *acc,
        }
    }
}

impl Condition {
    pub fn evaluate(&self, acc: &i64) -> bool {
        match self {
            Condition::LessThan(v) => acc < v,
            Condition::MoreThan(v) => acc > v,
        }
    }

    pub fn get_matching_sub_range(&self, range: &Range) -> Option<Range> {
        match self {
            Condition::LessThan(v) => {
                if range.lower >= *v {
                    return None;
                }

                Some(Range {
                    lower: range.lower,
                    upper: range.upper.min(*v - 1),
                })
            }
            Condition::MoreThan(v) => {
                if range.upper <= *v {
                    return None;
                }

                Some(Range {
                    lower: range.lower.max(*v + 1),
                    upper: range.upper,
                })
            }
        }
    }

    pub fn get_non_matching_sub_range(&self, range: &Range) -> Option<Range> {
        match self {
            Condition::LessThan(v) => {
                // Target: greater or equal to v
                if range.upper < *v {
                    return None;
                }

                Some(Range {
                    lower: range.lower.max(*v),
                    upper: range.upper,
                })
            }
            Condition::MoreThan(v) => {
                // Target: lower or equal to v
                if range.lower > *v {
                    return None;
                }

                Some(Range {
                    lower: range.lower,
                    upper: range.upper.min(*v),
                })
            }
        }
    }
}

// Part two

#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
pub(super) struct Range {
    /// Lowest value of the range, included
    pub lower: i64,
    /// Highest value of the range, included
    pub upper: i64,
}

impl Range {
    /// Build a range containing a single value
    pub fn single(value: i64) -> Self {
        Self {
            lower: value,
            upper: value,
        }
    }

    pub fn from_unsorted(a: i64, b: i64) -> Self {
        Self {
            lower: a.min(b),
            upper: a.max(b),
        }
    }

    #[inline]
    pub fn contains(&self, value: &i64) -> bool {
        self.lower <= *value && *value <= self.upper
    }

    #[inline]
    pub fn len(&self) -> i64 {
        self.upper - self.lower + 1
    }

    /// Merge with another range.
    ///
    /// # Returns
    /// `true` if they could be merged, in which case `self` is modified.
    /// `false` if they couldn't.
    pub fn try_merge_with(&mut self, other: &Self) -> bool {
        if self.lower <= other.lower && other.upper <= self.upper {
            // Other is included in self
            true
        } else if other.lower <= self.lower && self.upper <= other.upper {
            // Self is included in other
            self.lower = other.lower;
            self.upper = other.upper;
            true
        } else if self.contains(&other.lower) || self.contains(&other.upper) {
            // Partially overlap
            self.lower = self.lower.min(other.lower);
            self.upper = other.upper.max(other.upper);
            true
        } else if self.upper == other.lower - 1 {
            // Other is juste after self
            self.upper = other.upper;
            true
        } else if other.upper == self.lower - 1 {
            // Other is juste before self
            self.lower = other.lower;
            true
        } else {
            // Completely disjoined
            false
        }
    }
}

// Misc

impl Debug for Operation {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let instruction: String = match self.instruction {
            Instruction::Add(v) => format!("acc + {v}"),
            Instruction::Sub(v) => format!("{v} - acc"),
        };
        let condition: String = match self.condition {
            None => String::from(""),
            Some(Condition::LessThan(v)) => format!(" if acc < {v}"),
            Some(Condition::MoreThan(v)) => format!(" if acc > {v}"),
        };
        write!(f, "acc = {instruction}{condition}")
    }
}

impl Debug for Range {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        if self.lower == self.upper {
            write!(f, "[{}]", self.lower)
        } else {
            write!(f, "[{} -> {}]", self.lower, self.upper)
        }
    }
}
