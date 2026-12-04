use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Error parsing input: {0}")]
    ParsingError(#[from] std::num::ParseIntError),
}

pub fn solve(input: &str) -> Result<usize, Error> {
    let bytes = input.as_bytes().iter().filter(|ch| **ch != b'\n');
    let total_length = bytes.clone().count();
    for length in 1..total_length {
        if check_instructions(&bytes, length) {
            return Ok(length);
        }
    }
    Ok(total_length)
}

fn check_instructions<'a, T>(line: &T, length: usize) -> bool
where
    T: Iterator<Item = &'a u8> + Clone,
{
    (0..length).all(|i| {
        let mut instruction = b'?';
        for character in line.clone().skip(i).step_by(length) {
            if instruction == b'?' {
                instruction = *character;
            } else if *character != b'?' && *character != instruction {
                return false;
            }
        }
        true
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
