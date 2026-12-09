use aoc26_macros::AocTileEnum;

use crate::prelude::*;

#[derive(AocTileEnum, Clone, Copy, Debug, Default)]
pub(super) enum Tile09 {
    #[chr = '#']
    Obstruction,
    #[chr = '.']
    #[default]
    Damaged,
    #[chr = '|']
    Vertical,
    #[chr = '-']
    Horizontal,
    #[chr = 'F']
    CornerF,
    #[chr = '7']
    Corner7,
    #[chr = 'L']
    CornerL,
    #[chr = 'J']
    CornerJ,
}

impl Tile09 {
    pub fn print_time(&self) -> u64 {
        match self {
            Tile09::Obstruction => 0,
            Tile09::Damaged => 0,
            Tile09::Vertical => 2,
            Tile09::Horizontal => 3,
            Tile09::CornerF => 5,
            Tile09::Corner7 => 7,
            Tile09::CornerL => 11,
            Tile09::CornerJ => 13,
        }
    }

    // From connections

    pub fn from_two_connections(dir1: &Direction, dir2: &Direction) -> Self {
        Self::_from_two_connections(dir1, dir2, false)
    }

    fn _from_two_connections(dir1: &Direction, dir2: &Direction, reverse: bool) -> Self {
        match (dir1, dir2) {
            (Direction::N, Direction::E) => Tile09::CornerL,
            (Direction::N, Direction::S) => Tile09::Vertical,
            (Direction::N, Direction::W) => Tile09::CornerJ,
            (Direction::E, Direction::S) => Tile09::CornerF,
            (Direction::E, Direction::W) => Tile09::Horizontal,
            (Direction::S, Direction::W) => Tile09::Corner7,
            _ => {
                if !reverse {
                    Self::_from_two_connections(dir2, dir1, true)
                } else {
                    unreachable!("Unable to find Tile09 from connections")
                }
            }
        }
    }

    // From blocked connections

    pub fn from_two_blocked(dir1: &Direction, dir2: &Direction) -> Self {
        Self::_from_two_blocked(dir1, dir2, false)
    }

    fn _from_two_blocked(dir1: &Direction, dir2: &Direction, reverse: bool) -> Self {
        match (dir1, dir2) {
            (Direction::N, Direction::E) => Tile09::Corner7,
            (Direction::N, Direction::S) => Tile09::Horizontal,
            (Direction::N, Direction::W) => Tile09::CornerF,
            (Direction::E, Direction::S) => Tile09::CornerJ,
            (Direction::E, Direction::W) => Tile09::Vertical,
            (Direction::S, Direction::W) => Tile09::CornerL,
            _ => {
                if !reverse {
                    Self::_from_two_blocked(dir2, dir1, true)
                } else {
                    unreachable!("Unable to find Tile09 from blocked connections")
                }
            }
        }
    }

    // Connected when at

    pub fn connect_when_at(&self, direction: &Direction) -> Option<bool> {
        match direction {
            Direction::N => self.connect_when_at_north(),
            Direction::E => self.connect_when_at_east(),
            Direction::S => self.connect_when_at_south(),
            Direction::W => self.connect_when_at_west(),
            _ => unreachable!(),
        }
    }

    /// Can link to the tile at the south?
    fn connect_when_at_north(&self) -> Option<bool> {
        match self {
            Tile09::Obstruction => Some(false),
            Tile09::Damaged => None,
            Tile09::Vertical => Some(true),
            Tile09::Horizontal => Some(false),
            Tile09::CornerF => Some(true),
            Tile09::Corner7 => Some(true),
            Tile09::CornerL => Some(false),
            Tile09::CornerJ => Some(false),
        }
    }

    /// Can link to the tile at the north?
    fn connect_when_at_south(&self) -> Option<bool> {
        match self {
            Tile09::Obstruction => Some(false),
            Tile09::Damaged => None,
            Tile09::Vertical => Some(true),
            Tile09::Horizontal => Some(false),
            Tile09::CornerF => Some(false),
            Tile09::Corner7 => Some(false),
            Tile09::CornerL => Some(true),
            Tile09::CornerJ => Some(true),
        }
    }

    /// Can link to the tile at the east?
    fn connect_when_at_west(&self) -> Option<bool> {
        match self {
            Tile09::Obstruction => Some(false),
            Tile09::Damaged => None,
            Tile09::Vertical => Some(false),
            Tile09::Horizontal => Some(true),
            Tile09::CornerF => Some(true),
            Tile09::Corner7 => Some(false),
            Tile09::CornerL => Some(true),
            Tile09::CornerJ => Some(false),
        }
    }

    /// Can link to the tile at the west?
    fn connect_when_at_east(&self) -> Option<bool> {
        match self {
            Tile09::Obstruction => Some(false),
            Tile09::Damaged => None,
            Tile09::Vertical => Some(false),
            Tile09::Horizontal => Some(true),
            Tile09::CornerF => Some(false),
            Tile09::Corner7 => Some(true),
            Tile09::CornerL => Some(false),
            Tile09::CornerJ => Some(true),
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_connections() {
        assert_eq!(Some(true), Tile09::CornerF.connect_when_at_north());
        assert_eq!(Some(true), Tile09::CornerF.connect_when_at_west());
        assert_eq!(Some(false), Tile09::CornerF.connect_when_at_south());
        assert_eq!(Some(false), Tile09::CornerF.connect_when_at_east());

        assert_eq!(Some(true), Tile09::Vertical.connect_when_at_north());
        assert_eq!(Some(false), Tile09::Vertical.connect_when_at_west());
        assert_eq!(Some(true), Tile09::Vertical.connect_when_at_south());
        assert_eq!(Some(false), Tile09::Vertical.connect_when_at_east());

        assert_eq!(Some(false), Tile09::Horizontal.connect_when_at_north());
        assert_eq!(Some(true), Tile09::Horizontal.connect_when_at_west());
        assert_eq!(Some(false), Tile09::Horizontal.connect_when_at_south());
        assert_eq!(Some(true), Tile09::Horizontal.connect_when_at_east());
    }
}
