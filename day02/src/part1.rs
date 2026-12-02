use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Invalid character: {0}")]
    InvalidCharacter(char),
}

pub fn solve(input: &str) -> Result<usize, Error> {
    let mut total = 0;
    let mut current = 'r';
    for next in input.trim().chars() {
        let distance = match (current, next) {
            ('r', 'o') | ('o', 'y') | ('y', 'g') | ('g', 'b') | ('b', 'v') | ('v', 'r') => 1,
            ('r', 'y') | ('o', 'g') | ('y', 'b') | ('g', 'v') | ('b', 'r') | ('v', 'o') => 2,
            ('r', 'g') | ('o', 'b') | ('y', 'v') | ('g', 'r') | ('b', 'o') | ('v', 'y') => 3,
            ('r', 'b') | ('o', 'v') | ('y', 'r') | ('g', 'o') | ('b', 'y') | ('v', 'g') => 4,
            ('r', 'v') | ('o', 'r') | ('y', 'o') | ('g', 'y') | ('b', 'g') | ('v', 'b') => 5,
            ('r', 'r') | ('o', 'o') | ('y', 'y') | ('g', 'g') | ('b', 'b') | ('v', 'v') => 6,
            _ => Err(Error::InvalidCharacter(next))?,
        };
        total += distance;
        current = next;
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("obbvb", 16)]
    #[case("roygbv", 11)]
    #[case("vbgyor", 30)]
    #[case("vvvvvv", 35)]
    fn example(#[case] input: &str, #[case] expected: usize) {
        let result = solve(input).unwrap();
        assert_eq!(result, expected);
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
