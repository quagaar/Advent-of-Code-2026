use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Error parsing input: {0}")]
    ParsingError(#[from] std::num::ParseIntError),
}

pub fn solve(input: &str) -> Result<usize, Error> {
    let map = input
        .trim()
        .lines()
        .map(|line| line.as_bytes())
        .collect::<Vec<_>>();
    let map_size = map.len();
    assert!(map.iter().all(|row| row.len() == map_size));
    let mut squares = 0;
    for square_size in 1..map_size {
        for rot in 0..square_size {
            for row in 0..map_size - square_size {
                let row1 = map[row];
                let row2 = map[row + rot];
                let row3 = map[row + square_size - rot];
                let row4 = map[row + square_size];
                for col in 0..map_size - square_size {
                    if row1[col + rot] == b'#'
                        && row2[col + square_size] == b'#'
                        && row3[col] == b'#'
                        && row4[col + square_size - rot] == b'#'
                    {
                        squares += 1;
                    }
                }
            }
        }
    }
    Ok(squares)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case(include_str!("../examples/one_rotated_square_1.txt"))]
    #[case(include_str!("../examples/one_rotated_square_2.txt"))]
    #[case(include_str!("../examples/one_rotated_square_3.txt"))]
    #[case(include_str!("../examples/one_rotated_square_4.txt"))]
    fn one_rotated_square_example(#[case] input: &str) {
        let result = solve(input).unwrap();
        assert_eq!(result, 1);
    }

    #[rstest]
    #[case(include_str!("../examples/six_rotated_square_1.txt"))]
    #[case(include_str!("../examples/six_rotated_square_2.txt"))]
    fn six_rotated_square_example(#[case] input: &str) {
        let result = solve(input).unwrap();
        assert_eq!(result, 6);
    }

    #[test]
    fn five_rotated_square_example() {
        let input = include_str!("../examples/five_rotated_square.txt");
        let result = solve(input).unwrap();
        assert_eq!(result, 5);
    }

    #[test]
    fn many_rotated_square_example() {
        let input = include_str!("../examples/196_rotated_square.txt");
        let result = solve(input).unwrap();
        assert_eq!(result, 196);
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
