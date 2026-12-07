use std::{
    collections::{BTreeSet, HashMap},
    fmt::Debug,
};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Invalid input")]
    InvalidInput,
    #[error("Error parsing input: {0}")]
    ParsingError(#[from] std::num::ParseIntError),
    #[error("Instruction not found: {0}")]
    InstructionNotFound(String),
    #[error("Location not found: {0}")]
    LocationNotFound(&'static str),
    #[error("Unable to solve")]
    UnableToSolve,
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Instruction<'a> {
    At(i32, i32),
    From(i32, i32, &'a str),
    Between(&'a str, &'a str),
    ExtendsFrom(&'a str, &'a str),
}

impl Debug for Instruction<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Instruction::At(x, y) => write!(f, "at ({}, {})", x, y),
            Instruction::From(dx, dy, other) => write!(f, "({}, {}) from {}", dx, dy, other),
            Instruction::Between(a, b) => write!(f, "between {} and {}", a, b),
            Instruction::ExtendsFrom(a, b) => write!(f, "extends from {} to {}", a, b),
        }
    }
}

type InstructionMap<'a> = HashMap<&'a str, BTreeSet<Instruction<'a>>>;

pub fn solve(input: &str) -> Result<(i32, i32), Error> {
    let mut instructions = parse_input(input)?;
    let mut positions = HashMap::new();
    get_position("X", &mut instructions, &mut positions)
}

fn parse_input<'a>(input: &'a str) -> Result<InstructionMap<'a>, Error> {
    let mut result: InstructionMap<'a> = HashMap::new();
    let mut betweens: HashMap<&str, Vec<(&'a str, &'a str)>> = HashMap::new();

    for line in input.lines() {
        let (id, instruction) = parse_line(line)?;
        match instruction {
            Instruction::Between(a, b) => {
                result
                    .entry(a)
                    .or_default()
                    .insert(Instruction::ExtendsFrom(b, id));
                result
                    .entry(b)
                    .or_default()
                    .insert(Instruction::ExtendsFrom(a, id));
                betweens.entry(id).or_default().push((a, b));
            }
            Instruction::From(dx, dy, other) => {
                result
                    .entry(other)
                    .or_default()
                    .insert(Instruction::From(-dx, -dy, id));
            }
            _ => {}
        }
        result.entry(id).or_default().insert(instruction);
    }

    let mut extra_instructions = vec![];
    for (id, others) in betweens {
        if let Some(instructions) = result.get(id) {
            for instruction in instructions.iter() {
                if let Instruction::From(dx, dy, other) = instruction {
                    for (a, b) in others.iter() {
                        if other == a {
                            extra_instructions.push((*b, Instruction::From(*dx, *dy, id)));
                            extra_instructions.push((id, Instruction::From(-*dx, -*dy, b)));
                            extra_instructions.push((*b, Instruction::From(*dx * 2, *dy * 2, a)));
                            extra_instructions.push((*a, Instruction::From(-*dx * 2, -*dy * 2, b)));
                        }
                        if other == b {
                            extra_instructions.push((*a, Instruction::From(*dx, *dy, id)));
                            extra_instructions.push((id, Instruction::From(-*dx, -*dy, a)));
                            extra_instructions.push((*a, Instruction::From(*dx * 2, *dy * 2, b)));
                            extra_instructions.push((*b, Instruction::From(-*dx * 2, -*dy * 2, a)));
                        }
                    }
                }
            }
        }
    }
    for (id, instruction) in extra_instructions {
        println!("Adding extra instruction for {}: {:?}", id, instruction);
        result.entry(id).or_default().insert(instruction);
    }

    // for (id, instructions) in &result {
    //     println!("{}: {:?}", id, instructions);
    // }

    Ok(result)
}

fn parse_line<'a>(s: &'a str) -> Result<(&'a str, Instruction<'a>), Error> {
    let (id, remain) = s.split_once(" is ").ok_or(Error::InvalidInput)?;
    let instruction = match remain {
        s if s.starts_with("at ") => {
            let (x, y) = s[3..].split_once(',').ok_or(Error::InvalidInput)?;
            let x: i32 = x.parse()?;
            let y: i32 = y.parse()?;
            Instruction::At(x, y)
        }
        s if s.starts_with("between ") => {
            let (a, b) = s[8..].split_once(" and ").ok_or(Error::InvalidInput)?;
            Instruction::Between(a, b)
        }
        s if s.contains(" from ") => {
            let (diff, other) = s.split_once(" from ").ok_or(Error::InvalidInput)?;
            let (dx, dy) = diff.split_once(',').ok_or(Error::InvalidInput)?;
            let dx: i32 = dx.parse()?;
            let dy: i32 = dy.parse()?;
            Instruction::From(dx, dy, other)
        }
        _ => return Err(Error::InvalidInput),
    };
    Ok((id, instruction))
}

fn get_position<'a>(
    id: &'a str,
    instruction_map: &mut InstructionMap<'a>,
    positions: &mut HashMap<&'a str, (i32, i32)>,
) -> Result<(i32, i32), Error> {
    if let Some(&pos) = positions.get(id) {
        return Ok(pos);
    }
    println!("Getting position for {}", id);
    let instructions = instruction_map
        .remove(id)
        .ok_or(Error::InstructionNotFound(id.to_owned()))?;
    // dbg!(&instructions);
    for instruction in &instructions {
        if let Ok(pos) = apply_instruction(instruction, instruction_map, positions) {
            println!("Got position for {}", id);
            positions.insert(id, pos);
            return Ok(pos);
        }
    }
    println!("Unable to get position for {}", id);
    instruction_map.insert(id, instructions);
    Err(Error::UnableToSolve)
}

fn apply_instruction<'a>(
    instruction: &Instruction<'a>,
    instructions: &mut InstructionMap<'a>,
    positions: &mut HashMap<&'a str, (i32, i32)>,
) -> Result<(i32, i32), Error> {
    match instruction {
        Instruction::At(x, y) => Ok((*x, *y)),
        Instruction::From(dx, dy, other) => {
            let (ox, oy) = get_position(other, instructions, positions)?;
            Ok((ox + dx, oy + dy))
        }
        Instruction::Between(a, b) => {
            let (ax, ay) = get_position(a, instructions, positions)?;
            let (bx, by) = get_position(b, instructions, positions)?;
            let x = (ax + bx) / 2;
            let y = (ay + by) / 2;
            Ok((x, y))
        }
        Instruction::ExtendsFrom(a, b) => {
            let (ax, ay) = get_position(a, instructions, positions)?;
            let (bx, by) = get_position(b, instructions, positions)?;
            let dx = bx - ax;
            let dy = by - ay;
            Ok((bx + dx, by + dy))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../example.txt");

    #[test]
    #[ignore = "not done yet"]
    fn example() {
        let result = solve(EXAMPLE).unwrap();
        assert_eq!(result, (0, 0));
    }

    #[cfg(input_txt)]
    #[cfg(part2_txt)]
    #[test]
    fn result() {
        let expected = include_str!("../part2.txt").trim().parse().unwrap();
        let result = solve(super::super::INPUT).unwrap();
        assert_eq!(result, expected);
    }
}
