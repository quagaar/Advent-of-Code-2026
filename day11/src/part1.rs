use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::line_ending,
    combinator::opt,
    multi::many1,
    sequence::{pair, preceded, terminated},
};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Error parsing input: {0}")]
    ParsingError(nom::Err<nom::error::Error<String>>),
}

impl From<nom::Err<nom::error::Error<&str>>> for Error {
    fn from(err: nom::Err<nom::error::Error<&str>>) -> Self {
        Error::ParsingError(err.map_input(|s| s.to_string()))
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Action {
    Add(i64),
    SubFrom(i64),
}

#[derive(Debug, PartialEq, Eq)]
enum Condition {
    LessThan(i64),
    GreaterThan(i64),
}

#[derive(Debug, PartialEq, Eq)]
struct Instruction {
    action: Action,
    condition: Option<Condition>,
}

fn parse_add_action(input: &str) -> IResult<&str, Action> {
    let (remaining, x) = preceded(tag("acc + "), nom::character::complete::i64).parse(input)?;
    Ok((remaining, Action::Add(x)))
}

fn parse_sub_from_action(input: &str) -> IResult<&str, Action> {
    let (remaining, x) = terminated(nom::character::complete::i64, tag(" - acc")).parse(input)?;
    Ok((remaining, Action::SubFrom(x)))
}

fn parse_action(input: &str) -> IResult<&str, Action> {
    alt((parse_add_action, parse_sub_from_action)).parse(input)
}

fn parse_less_than_condition(input: &str) -> IResult<&str, Condition> {
    let (remaining, x) = preceded(tag(" if acc < "), nom::character::complete::i64).parse(input)?;
    Ok((remaining, Condition::LessThan(x)))
}

fn parse_greater_than_condition(input: &str) -> IResult<&str, Condition> {
    let (remaining, x) = preceded(tag(" if acc > "), nom::character::complete::i64).parse(input)?;
    Ok((remaining, Condition::GreaterThan(x)))
}

fn parse_condition(input: &str) -> IResult<&str, Option<Condition>> {
    opt(alt((
        parse_less_than_condition,
        parse_greater_than_condition,
    )))
    .parse(input)
}

fn parse_instruction(line: &str) -> IResult<&str, Instruction> {
    let (remaining, (action, condition)) = terminated(
        preceded(tag("acc = "), pair(parse_action, parse_condition)),
        opt(line_ending),
    )
    .parse(line)?;

    Ok((remaining, Instruction { action, condition }))
}

fn parse_instructions(input: &str) -> IResult<&str, Vec<Instruction>> {
    many1(parse_instruction).parse(input)
}

impl Instruction {
    fn apply(&self, acc: i64) -> i64 {
        match self.condition {
            Some(Condition::LessThan(x)) if acc >= x => return acc,
            Some(Condition::GreaterThan(x)) if acc <= x => return acc,
            _ => {}
        }
        match self.action {
            Action::Add(x) => acc + x,
            Action::SubFrom(x) => x - acc,
        }
    }
}

pub fn solve(input: &str) -> Result<i64, Error> {
    let (_, instructions) = parse_instructions(input)?;
    Ok(instructions
        .into_iter()
        .fold(2026, |acc, instruction| instruction.apply(acc)))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../example.txt");

    #[test]
    fn example() {
        let result = solve(EXAMPLE).unwrap();
        assert_eq!(result, 3545);
    }

    #[cfg(input_txt)]
    #[cfg(part1_txt)]
    #[test]
    fn result() {
        let expected = include_str!("../part1.txt").trim().parse().unwrap();
        let result = solve(super::super::INPUT).unwrap();
        assert_eq!(result, expected);
    }
}
