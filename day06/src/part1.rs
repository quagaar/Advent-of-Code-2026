use std::collections::HashMap;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Error parsing input: {0}")]
    ParsingError(#[from] std::num::ParseIntError),
    #[error("Not found")]
    NotFound,
}

pub fn solve(input: &str) -> Result<u16, Error> {
    let grid = parse_input(input)?;
    let mut inner = grid
        .iter()
        .filter_map(|(&id, others)| (others.len() == 4).then_some(id))
        .collect::<Vec<_>>();
    while inner.len() > 1 {
        let next = inner
            .iter()
            .copied()
            .filter(|&id| grid[&id].iter().all(|&x| inner.contains(&x)))
            .collect::<Vec<_>>();
        inner = next;
    }
    inner.pop().ok_or(Error::NotFound)
}

fn parse_input(input: &str) -> Result<HashMap<u16, Vec<u16>>, Error> {
    let mut grid = HashMap::new();
    for line in input.lines() {
        let (id, others) = line.split_once('-').unwrap();
        let id = id.parse::<u16>()?;
        for other in others.split(',') {
            let other = other.parse::<u16>()?;
            grid.entry(id).or_insert_with(Vec::new).push(other);
            grid.entry(other).or_insert_with(Vec::new).push(id);
        }
    }
    Ok(grid)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../example.txt");

    #[test]
    fn example() {
        let result = solve(EXAMPLE).unwrap();
        assert_eq!(result, 6);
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
