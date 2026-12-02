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
            // roygbv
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

    #[test]
    fn example1() {
        let result = solve("rybryb").unwrap();
        assert_eq!(result, 32);
    }

    #[test]
    fn example2() {
        let result = solve("vrvbvg").unwrap();
        assert_eq!(result, 33);
    }

    #[test]
    fn example3() {
        let result = solve("groovyyoyo").unwrap();
        assert_eq!(result, 55);
    }

    #[test]
    fn example4() {
        let result = solve("roygbvroygbvroygbv").unwrap();
        assert_eq!(result, 103);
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
