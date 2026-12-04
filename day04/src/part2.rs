use itertools::Itertools;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("No valid Length found")]
    NoValidLength,
}

pub fn solve(input: &str) -> Result<usize, Error> {
    let bytes = input.as_bytes().iter().filter(|ch| **ch != b'\n');
    let total_length = bytes.clone().count();
    (1..total_length)
        .into_iter()
        .find(|&length| check_instructions(&bytes, length))
        .or(Some(total_length))
        .ok_or(Error::NoValidLength)
}

fn check_instructions<'a, T>(line: &T, length: usize) -> bool
where
    T: Iterator<Item = &'a u8> + Clone,
{
    line.clone()
        .chunks(length)
        .into_iter()
        .try_fold(vec![b'?'; length], |mut acc, chunk| {
            for (i, &ch) in chunk.enumerate() {
                if acc[i] == b'?' {
                    acc[i] = ch;
                } else if ch != b'?' && ch != acc[i] {
                    return None;
                }
            }
            Some(acc)
        })
        .is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../example2.txt");

    #[test]
    fn example() {
        let result = solve(EXAMPLE).unwrap();
        assert_eq!(result, 16);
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
