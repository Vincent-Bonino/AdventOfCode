use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::character::complete::alpha1;
use nom::character::complete::i32 as i32_parser;
use nom::combinator::map_res;
use nom::error::ErrorKind;
use nom::sequence::separated_pair;
use nom::{IResult, Parser};
use rapidhash::RapidHashMap;

use crate::coord;
use crate::prelude::*;

use super::model::PositionInstruction;

pub(super) fn parse_input(input: &str) -> RapidHashMap<String, PositionInstruction> {
    input.lines().map(|l| parse_line(l).unwrap().1).collect()
}

fn parse_line(line: &str) -> IResult<&str, (String, PositionInstruction)> {
    map_res(
        (alpha1, tag(" is "), alt((parse_at, parse_from, parse_between))),
        |(location, _, instruction)| Ok::<_, ErrorKind>((String::from(location), instruction)),
    )
    .parse(line)
}

fn parse_at(value: &str) -> IResult<&str, PositionInstruction> {
    map_res((tag("at "), coordinates), |(_, coord)| {
        Ok::<_, ErrorKind>(PositionInstruction::At(coord))
    })
    .parse(value)
}

fn parse_from(value: &str) -> IResult<&str, PositionInstruction> {
    map_res((coordinates, tag(" from "), alpha1), |(coord, _, reference)| {
        Ok::<_, ErrorKind>(PositionInstruction::From(String::from(reference), coord))
    })
    .parse(value)
}

fn parse_between(value: &str) -> IResult<&str, PositionInstruction> {
    map_res(
        (tag("between "), separated_pair(alpha1, tag(" and "), alpha1)),
        |(_, (left, right))| Ok::<_, ErrorKind>(PositionInstruction::Between(String::from(left), String::from(right))),
    )
    .parse(value)
}

fn coordinates(value: &str) -> IResult<&str, Coordinates> {
    map_res(separated_pair(i32_parser, tag(","), i32_parser), |(x, y)| {
        Ok::<_, ErrorKind>(coord!(x, y))
    })
    .parse(value)
}
