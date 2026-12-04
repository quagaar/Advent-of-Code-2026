use rayon::prelude::*;
use thiserror::Error;

#[derive(Debug, Error, PartialEq)]
pub enum Error {
    #[error("Error parsing input: {0}")]
    ParsingError(#[from] std::num::ParseIntError),
}

pub fn solve(input: &str) -> Result<usize, Error> {
    input.par_lines().map(process_line).sum()
}

fn process_line(line: &str) -> Result<usize, Error> {
    let line = line.as_bytes();
    for length in 1..line.len() {
        if check_instructions(line, length) {
            return Ok(length);
        }
    }
    Ok(line.len())
}

fn check_instructions(line: &[u8], length: usize) -> bool {
    (0..length).all(|i| {
        let mut ch = b'?';
        let mut pos = i;
        while pos < line.len() {
            if ch == b'?' {
                ch = line[pos];
            } else if line[pos] != b'?' && line[pos] != ch {
                return false;
            }
            pos += length;
        }
        true
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("rgbrgbrgbr", 3)]
    #[case("?rv", 2)]
    #[case("o??v???y", 5)]
    #[case("??bg?v??", 4)]
    #[case("??b?????", 1)]
    #[case("???", 1)]
    #[case("", 0)]
    fn process_line(#[case] input: &str, #[case] expected: usize) {
        let result = super::process_line(input);
        assert_eq!(result, Ok(expected));
    }

    const EXAMPLE: &str = include_str!("../example.txt");

    #[test]
    fn example() {
        let result = solve(EXAMPLE).unwrap();
        assert_eq!(result, 16);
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
