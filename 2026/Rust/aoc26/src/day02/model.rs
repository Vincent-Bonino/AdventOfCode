#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum WaypointColor {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl WaypointColor {
    pub(crate) const COUNT: i32 = 6;

    pub fn from_char(value: char) -> Self {
        match value {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            _ => unreachable!("Invalid WaypointColor"),
        }
    }

    pub fn as_int(&self) -> i32 {
        match self {
            WaypointColor::Red => 0,
            WaypointColor::Orange => 1,
            WaypointColor::Yellow => 2,
            WaypointColor::Green => 3,
            WaypointColor::Blue => 4,
            WaypointColor::Violet => 5,
        }
    }

    pub fn get_distance_to(&self, other: &Self) -> i32 {
        let self_value: i32 = self.as_int();
        let other_value: i32 = other.as_int();

        let diff: i32 = other_value - self_value;
        if diff > 0 { diff } else { Self::COUNT + diff } // '+' because diff is negative
    }
}

#[cfg(test)]
mod test {
    use super::WaypointColor;

    #[test]
    fn test_get_distance_to() {
        assert_eq!(WaypointColor::Red.get_distance_to(&WaypointColor::Violet), 5);
        assert_eq!(WaypointColor::Violet.get_distance_to(&WaypointColor::Red), 1);

        // Example
        assert_eq!(WaypointColor::Red.get_distance_to(&WaypointColor::Orange), 1);
        assert_eq!(WaypointColor::Orange.get_distance_to(&WaypointColor::Blue), 3);
        assert_eq!(WaypointColor::Blue.get_distance_to(&WaypointColor::Blue), 6);
        assert_eq!(WaypointColor::Blue.get_distance_to(&WaypointColor::Violet), 1);
        assert_eq!(WaypointColor::Violet.get_distance_to(&WaypointColor::Blue), 5);
    }
}
