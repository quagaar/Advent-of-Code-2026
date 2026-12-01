use std::collections::HashMap;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Error parsing input: {0}")]
    ParsingError(#[from] std::num::ParseIntError),
}

pub fn solve(input: &str) -> Result<usize, Error> {
    let mut counts = HashMap::new();
    let ids = input.lines().map(|line| line.parse::<usize>());
    for id in ids {
        let id = id?;
        *counts.entry(id).or_insert(0usize) += 1;
    }
    let mut counts_vec = counts.into_iter().collect::<Vec<_>>();
    counts_vec.sort_by_key(|&(_, count)| count);
    Ok(counts_vec
        .into_iter()
        .rev()
        .take(3)
        .map(|(id, _)| id)
        .product())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../example.txt");

    #[test]
    fn example() {
        let result = solve(EXAMPLE).unwrap();
        assert_eq!(result, 186276);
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
