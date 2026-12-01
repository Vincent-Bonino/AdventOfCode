//! Traits used to generalize solutions.

mod aoc_day;
mod aoc_result;
mod aoc_solution;
mod benchmark;

// Public re-exports
pub use aoc_day::Aoc26Day;
pub use aoc_result::Aoc26Result;
pub use aoc_solution::Aoc26Solution;

#[cfg(feature = "benchmark")]
pub use aoc_result::format_duration;
