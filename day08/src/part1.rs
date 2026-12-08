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
        .ok_or(Error::InvalidInput)?;
    let password_start = lines
        .next()
        .ok_or(Error::InvalidInput)?
        .strip_prefix("Password start: ")
        .ok_or(Error::InvalidInput)?
        .parse::<usize>()?;
    let password_length = lines
        .next()
        .ok_or(Error::InvalidInput)?
        .strip_prefix("Password length: ")
        .ok_or(Error::InvalidInput)?
        .parse::<usize>()?;
    let mut entropy = seed.as_bytes().to_owned();
    for n in 1.. {
        if entropy.len() >= password_start + password_length {
            break;
        }
        let start = n - 1;
        let mut extra = entropy[start..start + n].to_vec();
        extra.reverse();
        entropy.extend(extra);
    }
    let password = &entropy[password_start - 1..password_start + password_length - 1];
    Ok(String::from_utf8_lossy(password).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../example.txt");

    #[test]
    fn example() {
        let result = solve(EXAMPLE).unwrap();
        assert_eq!(result, "dceacbed");
    }

    #[cfg(input_txt)]
    #[cfg(part1_txt)]
    #[test]
    fn result() {
        let expected = include_str!("../part1.txt").trim();
        let result = solve(super::super::INPUT).unwrap();
        assert_eq!(result, expected);
    }
}
