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
        let max_square_size = map_size - row;
        for (col, &cell) in row_data.iter().enumerate().take(map_size - 1) {
            if cell == b'#' {
                for square_size in 1..max_square_size {
                    let rot_min = square_size.saturating_sub(map_size - col - 1);
                    let rot_max = square_size.min(col + 1);
                    for rot in rot_min..rot_max {
                        let left = col - rot;
                        if map[row + rot][left + square_size] == b'#'
                            && map[row + square_size - rot][left] == b'#'
                            && map[row + square_size][left + square_size - rot] == b'#'
                        {
                            squares += 1;
                        }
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
