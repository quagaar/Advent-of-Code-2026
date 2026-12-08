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
    Alias(&'a str),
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
            Instruction::Alias(a) => write!(f, "alias {}", a),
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
    let mut vectors: HashMap<&str, HashMap<&str, (i32, i32)>> = HashMap::new();
    let mut betweens: HashMap<&str, Vec<(&'a str, &'a str)>> = HashMap::new();

    for line in input.lines() {
        let (id, instruction) = parse_line(line)?;
        match instruction {
            Instruction::Between(a, b) => {
                // Add the reverse instruction for the "Between" relationship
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
                // Add the reverse instruction for the "From" relationship
                result
                    .entry(other)
                    .or_default()
                    .insert(Instruction::From(-dx, -dy, id));
                // Store the vectors for later use
                vectors.entry(id).or_default().insert(other, (dx, dy));
                vectors.entry(other).or_default().insert(id, (-dx, -dy));
            }
            _ => {}
        }
        result.entry(id).or_default().insert(instruction);
    }

    // Extend vectors using the stored "From" relationships
    let vectors_clone = vectors.clone();
    for (id, links) in &mut vectors {
        loop {
            let new_links = extend_vectors(id, links, &vectors_clone);
            if new_links.is_empty() {
                break;
            }
            for (next, (dx, dy)) in new_links {
                links.insert(next, (dx, dy));
            }
        }
    }

    // Find alias nodes using extended vectors
    for (_id, links) in vectors {
        for (other, (dx, dy)) in &links {
            for (duplicate, (ddx, ddy)) in &links {
                if other != duplicate && dx == ddx && dy == ddy {
                    result
                        .entry(*other)
                        .or_default()
                        .insert(Instruction::Alias(duplicate));
                    result
                        .entry(*duplicate)
                        .or_default()
                        .insert(Instruction::Alias(other));
                }
            }
        }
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

fn extend_vectors<'a>(
    id: &'a str,
    links: &HashMap<&'a str, (i32, i32)>,
    vectors: &HashMap<&'a str, HashMap<&'a str, (i32, i32)>>,
) -> Vec<(&'a str, (i32, i32))> {
    let mut new_links = vec![];
    for (other, (dx, dy)) in links {
        if let Some(next_links) = vectors.get(other) {
            for (next, (other_dx, other_dy)) in next_links {
                if *next != id && !links.contains_key(next) {
                    let new_dx = dx + other_dx;
                    let new_dy = dy + other_dy;
                    new_links.push((*next, (new_dx, new_dy)));
                }
            }
        }
    }
    new_links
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
    loop {
        if let Some(&pos) = positions.get(id) {
            return Ok(pos);
        }

        // Attempt to resolve positions for all instructions in the map
        // This is a shallow attempt to resolve positions based on the current known positions
        let new_positions = instruction_map
            .iter()
            .filter_map(|(id, instructions)| {
                for instruction in instructions {
                    if let Some(pos) = apply_instruction(instruction, positions) {
                        // println!("Got position for {}", id);
                        return Some((*id, pos));
                    }
                }
                None
            })
            .collect::<Vec<_>>();

        // If no new positions were resolved, we cannot make further progress
        if new_positions.is_empty() {
            break;
        }

        // Insert the newly resolved positions into the positions map
        for (id, pos) in new_positions {
            println!("Found position for {} -> {:?}", id, pos);
            positions.insert(id, pos);
        }

        // Remove instructions for positions that have been resolved
        for id in positions.keys() {
            instruction_map.remove(id);
        }
    }

    for (id, instructions) in instruction_map {
        println!("{} : {:?}", id, instructions);
    }

    Err(Error::UnableToSolve)
}

fn apply_instruction<'a>(
    instruction: &Instruction<'a>,
    positions: &HashMap<&'a str, (i32, i32)>,
) -> Option<(i32, i32)> {
    match instruction {
        Instruction::At(x, y) => Some((*x, *y)),
        Instruction::Alias(a) => positions.get(a).copied(),
        Instruction::From(dx, dy, other) => {
            let (ox, oy) = positions.get(other)?;
            Some((ox + dx, oy + dy))
        }
        Instruction::Between(a, b) => {
            let (ax, ay) = positions.get(a)?;
            let (bx, by) = positions.get(b)?;
            let x = (ax + bx) / 2;
            let y = (ay + by) / 2;
            Some((x, y))
        }
        Instruction::ExtendsFrom(a, b) => {
            let (ax, ay) = positions.get(a)?;
            let (bx, by) = positions.get(b)?;
            let dx = bx - ax;
            let dy = by - ay;
            Some((bx + dx, by + dy))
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
