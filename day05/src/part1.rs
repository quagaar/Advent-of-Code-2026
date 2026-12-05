use std::collections::HashSet;
use std::str::FromStr;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Error parsing input: {0}")]
    ParsingError(#[from] std::num::ParseIntError),
}

#[derive(Debug, Clone, Copy)]
enum Button {
    AppendDigit(u8),
    MultiplyBy(u8),
    DivideBy(u8),
    Replace(u8, u8),
    ToOctal,
    Backspace,
}

pub fn solve(input: &str) -> Result<usize, Error> {
    let buttons = input
        .split_whitespace()
        .map(Button::from_str)
        .collect::<Result<Vec<_>, Error>>()?;
    let mut numbers = HashSet::new();
    for button in &buttons {
        let acc = button.press(0);
        numbers.insert(acc);
        for button in &buttons {
            let acc = button.press(acc);
            numbers.insert(acc);
            for button in &buttons {
                numbers.insert(button.press(acc));
            }
        }
    }
    Ok(numbers.iter().sum())
}

impl Button {
    fn press(&self, acc: usize) -> usize {
        match *self {
            Button::AppendDigit(digit) => acc * 10 + digit as usize,
            Button::MultiplyBy(digit) => acc * digit as usize,
            Button::DivideBy(digit) => acc / digit as usize,
            Button::Replace(from, to) => {
                let mut acc_str = acc.to_string();
                acc_str = acc_str.replace(&from.to_string(), &to.to_string());
                acc_str.parse().unwrap_or(acc)
            }
            Button::ToOctal => {
                let octal = format!("{:o}", acc);
                octal.parse().unwrap_or(acc)
            }
            Button::Backspace => acc / 10,
        }
    }
}

impl FromStr for Button {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim_prefix("[").trim_suffix("]") {
            "oct" => Ok(Button::ToOctal),
            "bksp" => Ok(Button::Backspace),
            s if s.starts_with("*") => s[1..]
                .parse()
                .map(Button::MultiplyBy)
                .map_err(Error::ParsingError),
            s if s.starts_with("/") => s[1..]
                .parse()
                .map(Button::DivideBy)
                .map_err(Error::ParsingError),
            s if s.contains("->") => {
                let parts = s.split_once("->").unwrap();
                let from = parts.0.parse()?;
                let to = parts.1.parse()?;
                Ok(Button::Replace(from, to))
            }
            s => s
                .parse()
                .map(Button::AppendDigit)
                .map_err(Error::ParsingError),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../example.txt");

    #[test]
    fn example() {
        let result = solve(EXAMPLE).unwrap();
        assert_eq!(result, 4268);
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
