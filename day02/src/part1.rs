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

    #[test]
    fn example1() {
        let result = solve("obbvb").unwrap();
        assert_eq!(result, 16);
    }

    #[test]
    fn example2() {
        let result = solve("roygbv").unwrap();
        assert_eq!(result, 11);
    }

    #[test]
    fn example3() {
        let result = solve("vbgyor").unwrap();
        assert_eq!(result, 30);
    }

    #[test]
    fn example4() {
        let result = solve("vvvvvv").unwrap();
        assert_eq!(result, 35);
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
