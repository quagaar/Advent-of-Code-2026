use rayon::prelude::*;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Invalid input")]
    InvalidInput,
    #[error("Error parsing input: {0}")]
    ParsingError(#[from] std::num::ParseIntError),
}

pub fn solve(input: &str) -> Result<String, Error> {
    let mut lines = input.lines();
    let seed = lines
        .next()
        .ok_or(Error::InvalidInput)?
        .strip_prefix("Seed: ")
        .ok_or(Error::InvalidInput)?
        .as_bytes();
    let password_start = lines
        .next()
        .ok_or(Error::InvalidInput)?
        .strip_prefix("Password start: ")
        .ok_or(Error::InvalidInput)?
        .parse::<usize>()?
        + 100000000000000;
    let password_length = lines
        .next()
        .ok_or(Error::InvalidInput)?
        .strip_prefix("Password length: ")
        .ok_or(Error::InvalidInput)?
        .parse::<usize>()?;
    let password: String = (0..password_length)
        .into_par_iter()
        .map(|i| {
            let idx = get_index(seed.len(), password_start - 1 + i);
            seed[idx] as char
        })
        .collect();
    Ok(password)
}

fn get_index(seed_length: usize, target: usize) -> usize {
    let mut index = target;

    while index >= seed_length {
        let mut length = seed_length;
        for step in 1.. {
            let new_length = length + step;
            if index < new_length {
                index = step * 2 - (index - length) - 2;
                break;
            }
            length = new_length;
        }
    }

    index
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../example.txt");

    #[test]
    fn example() {
        let result = solve(EXAMPLE).unwrap();
        assert_eq!(result, "edebcaac");
    }

    #[cfg(input_txt)]
    #[cfg(part2_txt)]
    #[test]
    fn result() {
        let expected = include_str!("../part2.txt").trim();
        let result = solve(super::super::INPUT).unwrap();
        assert_eq!(result, expected);
    }
}
