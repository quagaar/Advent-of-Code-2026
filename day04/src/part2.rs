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
    (0..length).all(|i| {
        line.clone()
            .skip(i)
            .step_by(length)
            .try_fold(b'?', |instruction, &character| {
                if instruction == b'?' {
                    Some(character)
                } else if character != b'?' && character != instruction {
                    None
                } else {
                    Some(instruction)
                }
            })
            .is_some()
    })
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
