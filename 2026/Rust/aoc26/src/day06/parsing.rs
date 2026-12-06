use nom::bytes::complete::tag;
use nom::character::complete::u32 as u32_parser;
use nom::combinator::map_res;
use nom::error::ErrorKind;
use nom::multi::{separated_list0, separated_list1};
use nom::{IResult, Parser};
use rapidhash::{HashMapExt, RapidHashMap};

use super::model::LightGrid;

pub(super) fn parse_input(input: &str) -> LightGrid {
    let mut graph: RapidHashMap<u32, Vec<u32>> = RapidHashMap::with_capacity(input.lines().count());

    for line in input.lines() {
        let (lhs, rhs): (u32, Vec<u32>) = parse_line(line).unwrap().1;

        // Add reversed link
        for v in &rhs {
            graph.entry(*v).and_modify(|list| list.push(lhs)).or_insert(vec![lhs]);
        }

        graph
            .entry(lhs)
            .and_modify(|list| list.extend_from_slice(&rhs))
            .or_insert(rhs);
    }

    LightGrid::new(graph)
}

fn parse_line(line: &str) -> IResult<&str, (u32, Vec<u32>)> {
    map_res(
        (u32_parser, tag("-"), separated_list1(tag(","), u32_parser)),
        |(val_in, _sep, val_out)| Ok::<_, ErrorKind>((val_in, val_out)),
    )
    .parse(line)
}
