use super::model::WaypointColor;

pub(super) fn parse_input(input: &str) -> Vec<WaypointColor> {
    input
        .lines()
        .flat_map(|l| l.chars())
        .map(WaypointColor::from_char)
        .collect()
}
