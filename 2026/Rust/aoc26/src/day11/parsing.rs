use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::character::complete::i64 as i64_parser;
use nom::combinator::{map_res, opt as optional_parser};
use nom::error::ErrorKind;
use nom::sequence::preceded;
use nom::{IResult, Parser};

use super::model::{Condition, Instruction, Operation};

const ACCUMULATOR: &str = "acc";
const INSTRUCTION_PREFIX: &str = "acc = ";
const CONDITION_PREFIX: &str = " if acc ";

pub(super) fn parse_input(input: &str) -> Vec<Operation> {
    input.lines().map(|l| operation(l).unwrap().1).collect()
}

fn operation(input: &str) -> IResult<&str, Operation> {
    map_res(
        (
            preceded(tag(INSTRUCTION_PREFIX), instruction),
            optional_parser(preceded(tag(CONDITION_PREFIX), condition)),
        ),
        |(instruction, condition)| Ok::<_, ErrorKind>(Operation { instruction, condition }),
    )
    .parse(input)
}

fn instruction(input: &str) -> IResult<&str, Instruction> {
    alt((instruction_add, instruction_sub)).parse(input)
}

fn instruction_add(input: &str) -> IResult<&str, Instruction> {
    map_res((tag(ACCUMULATOR), tag(" + "), i64_parser), |(_acc, _op, value)| {
        Ok::<_, ErrorKind>(Instruction::Add(value))
    })
    .parse(input)
}

fn instruction_sub(input: &str) -> IResult<&str, Instruction> {
    map_res((i64_parser, tag(" - "), tag(ACCUMULATOR)), |(value, _op, _acc)| {
        Ok::<_, ErrorKind>(Instruction::Sub(value))
    })
    .parse(input)
}

fn condition(input: &str) -> IResult<&str, Condition> {
    alt((condition_less, condition_more)).parse(input)
}

fn condition_less(input: &str) -> IResult<&str, Condition> {
    map_res((tag("< "), i64_parser), |(_op, value)| {
        Ok::<_, ErrorKind>(Condition::LessThan(value))
    })
    .parse(input)
}

fn condition_more(input: &str) -> IResult<&str, Condition> {
    map_res((tag("> "), i64_parser), |(_op, value)| {
        Ok::<_, ErrorKind>(Condition::MoreThan(value))
    })
    .parse(input)
}
