use crate::prelude::Coordinates;

#[derive(Debug)]
pub(super) enum PositionInstruction {
    At(Coordinates),
    From(String, Coordinates),
    Between(String, String),
}
