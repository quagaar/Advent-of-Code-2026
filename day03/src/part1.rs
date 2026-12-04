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
    for row in 0..map_size - 1 {
        let row_data = map[row];
        for col in 0..map_size - 1 {
            if row_data[col] == b'#' {
                let max_square_size = map_size - row.max(col);
                for square_size in 1..max_square_size {
                    let bottom = map[row + square_size];
                    if row_data[col + square_size] == b'#'
                        && bottom[col] == b'#'
                        && bottom[col + square_size] == b'#'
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
    #[case(include_str!("../examples/one_square_1.txt"))]
    #[case(include_str!("../examples/one_square_2.txt"))]
    #[case(include_str!("../examples/one_square_3.txt"))]
    #[case(include_str!("../examples/one_square_4.txt"))]
    fn one_square_example(#[case] input: &str) {
        let result = solve(input).unwrap();
        assert_eq!(result, 1);
    }

    #[rstest]
    #[case(include_str!("../examples/two_square_1.txt"))]
    #[case(include_str!("../examples/two_square_2.txt"))]
    #[case(include_str!("../examples/two_square_3.txt"))]
    #[case(include_str!("../examples/two_square_4.txt"))]
    fn two_square_example(#[case] input: &str) {
        let result = solve(input).unwrap();
        assert_eq!(result, 2);
    }

    #[test]
    fn five_square_example() {
        let input = include_str!("../examples/five_square.txt");
        let result = solve(input).unwrap();
        assert_eq!(result, 5);
    }

    #[test]
    fn thirty_square_example() {
        let input = include_str!("../examples/thirty_square.txt");
        let result = solve(input).unwrap();
        assert_eq!(result, 30);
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
