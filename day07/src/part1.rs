use std::collections::HashMap;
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
}

enum Instruction<'a> {
    At(i32, i32),
    From(i32, i32, &'a str),
    Between(&'a str, &'a str),
}

pub fn solve(input: &str) -> Result<(i32, i32), Error> {
    let mut instructions = input
        .lines()
        .map(parse_line)
        .collect::<Result<HashMap<_, _>, _>>()?;
    let mut positions = HashMap::new();
    get_position("SHOVEL", &mut instructions, &mut positions)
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
    instructions: &mut HashMap<&'a str, Instruction<'a>>,
    positions: &mut HashMap<&'a str, (i32, i32)>,
) -> Result<(i32, i32), Error> {
    if let Some(&pos) = positions.get(id) {
        return Ok(pos);
    }
    let instruction = instructions
        .remove(id)
        .ok_or(Error::InstructionNotFound(id.to_owned()))?;
    match instruction {
        Instruction::At(x, y) => {
            positions.insert(id, (x, y));
            Ok((x, y))
        }
        Instruction::From(dx, dy, other) => {
            let (ox, oy) = get_position(other, instructions, positions)?;
            let x = ox + dx;
            let y = oy + dy;
            positions.insert(id, (x, y));
            Ok((x, y))
        }
        Instruction::Between(a, b) => {
            let (ax, ay) = get_position(a, instructions, positions)?;
            let (bx, by) = get_position(b, instructions, positions)?;
            let x = (ax + bx) / 2;
            let y = (ay + by) / 2;
            positions.insert(id, (x, y));
            Ok((x, y))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../example.txt");

    #[test]
    fn example() {
        let result = solve(EXAMPLE).unwrap();
        assert_eq!(result, (10185, 13797));
    }

    #[cfg(input_txt)]
    #[cfg(part1_txt)]
    #[test]
    fn result() {
        let expected = include_str!("../part1.txt").trim();
        let result = format!("{:?}", solve(super::super::INPUT).unwrap());
        assert_eq!(result, expected);
    }
}
