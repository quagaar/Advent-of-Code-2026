use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Invalid character: {0}")]
    InvalidCharacter(char),
}

pub fn solve(input: &str) -> Result<usize, Error> {
    let mut counts = [0, 0, 0, 0, 0, 0];
    for next in input.trim().chars() {
        match next {
            'r' => counts[0] += 1,
            'v' => counts[1] += 1,
            'b' => counts[2] += 1,
            'g' => counts[3] += 1,
            'y' => counts[4] += 1,
            'o' => counts[5] += 1,
            _ => Err(Error::InvalidCharacter(next))?,
        }
    }
    let mut total = counts[0] * 6;
    total += counts[1] * 6;
    let mut adjust = 1;
    if counts[1] > 0 {
        total -= 1;
    } else {
        adjust += 1;
    }
    total += counts[2] * 6;
    if counts[2] > 0 {
        total -= adjust;
        adjust = 1;
    } else {
        adjust += 1;
    }
    total += counts[3] * 6;
    if counts[3] > 0 {
        total -= adjust;
        adjust = 1;
    } else {
        adjust += 1;
    }
    total += counts[4] * 6;
    if counts[4] > 0 {
        total -= adjust;
        adjust = 1;
    } else {
        adjust += 1;
    }
    total += counts[5] * 6;
    if counts[5] > 0 {
        total -= adjust;
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("rybryb", 32)]
    #[case("vrvbvg", 33)]
    #[case("groovyyoyo", 55)]
    #[case("roygbvroygbvroygbv", 103)]
    fn example(#[case] input: &str, #[case] expected: usize) {
        let result = solve(input).unwrap();
        assert_eq!(result, expected);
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
