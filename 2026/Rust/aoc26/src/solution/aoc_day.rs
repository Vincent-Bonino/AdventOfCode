/// Trait containing a single function, give the day of the puzzle.
///
/// Separated from [`Aoc26Solution`](crate::solution::Aoc26Solution) for practical reason:
/// since multiple block trait implementation is not possible, it was made
/// its own trait to be able to generate the impl block from a derive macro.
pub trait Aoc26Day {
    /// Return the numeric value of the day of the puzzle.
    fn get_day_number(&self) -> usize;
}
