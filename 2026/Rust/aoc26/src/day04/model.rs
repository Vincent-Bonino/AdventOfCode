use aoc26_macros::AocTileEnum;

#[derive(AocTileEnum, Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum BarcodeColor {
    #[chr = 'r']
    Red,
    #[chr = 'o']
    Orange,
    #[chr = 'y']
    Yellow,
    #[chr = 'g']
    Green,
    #[chr = 'b']
    Blue,
    #[chr = 'v']
    Violet,
    /// Special variant indicating an unknow value
    #[chr = '?']
    Unknown,
}
