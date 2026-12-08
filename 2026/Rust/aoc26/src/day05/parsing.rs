use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::character::complete::{line_ending, newline, u32 as u32_parser};
use nom::combinator::map_res;
use nom::error::ErrorKind;
use nom::multi::separated_list1;
use nom::sequence::{delimited, terminated};
use nom::{IResult, Parser};

use super::model::{Microwave, MicrowaveButton};

pub(super) fn parse_input(input: &str) -> Microwave {
    let (rem, buttons): (&str, Vec<MicrowaveButton>) = terminated(separated_list1(tag(" "), parse_button), line_ending)
        .parse(input)
        .unwrap();

    assert_eq!(rem, "");
    Microwave::new(buttons)
}

fn parse_button(button: &str) -> IResult<&str, MicrowaveButton> {
    delimited(
        tag("["),
        alt((
            button_replace,
            button_append,
            button_multiply,
            button_divide,
            button_octal,
            button_remove,
        )),
        tag("]"),
    )
    .parse(button)
}

fn button_append(button: &str) -> IResult<&str, MicrowaveButton> {
    map_res(u32_parser, |val| Ok::<_, ErrorKind>(MicrowaveButton::Append(val))).parse(button)
}

fn button_multiply(button: &str) -> IResult<&str, MicrowaveButton> {
    map_res((tag("*"), u32_parser), |(_, val)| {
        Ok::<_, ErrorKind>(MicrowaveButton::Multiply(val))
    })
    .parse(button)
}

fn button_divide(button: &str) -> IResult<&str, MicrowaveButton> {
    map_res((tag("/"), u32_parser), |(_, val)| {
        Ok::<_, ErrorKind>(MicrowaveButton::Divide(val))
    })
    .parse(button)
}

fn button_replace(button: &str) -> IResult<&str, MicrowaveButton> {
    map_res((u32_parser, tag("->"), u32_parser), |(lhs, _, rhs)| {
        Ok::<_, ErrorKind>(MicrowaveButton::Replace(lhs.to_string(), rhs.to_string()))
    })
    .parse(button)
}

fn button_octal(button: &str) -> IResult<&str, MicrowaveButton> {
    map_res(tag("oct"), |_| Ok::<_, ErrorKind>(MicrowaveButton::Octal)).parse(button)
}

fn button_remove(button: &str) -> IResult<&str, MicrowaveButton> {
    map_res(tag("bksp"), |_| Ok::<_, ErrorKind>(MicrowaveButton::Remove)).parse(button)
}
