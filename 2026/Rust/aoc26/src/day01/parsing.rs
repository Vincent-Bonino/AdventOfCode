use nom::IResult;
use nom::character::complete::u32 as u32_parser;
use nom::combinator::map_res;

pub(super) fn parse_input(input: &str) -> Vec<u32> {
    input.lines().map(|l| parse_line(l).unwrap().1).collect()
}

fn parse_line(line: &str) -> IResult<&str, u32> {
    u32_parser(line)
}
