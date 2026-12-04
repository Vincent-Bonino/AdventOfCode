use super::model::BarcodeColor;

pub(super) fn parse_input(input: &str) -> Vec<Vec<BarcodeColor>> {
    input
        .lines()
        .map(|l| {
            l.chars()
                .map(|c| BarcodeColor::try_from(c).expect("Unknown color"))
                .collect()
        })
        .collect()
}
