use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Error parsing input: {0}")]
    ParsingError(#[from] std::num::ParseIntError),
}

pub fn solve(input: &str) -> Result<usize, Error> {
    let mut map = input
        .trim()
        .lines()
        .map(|line| line.as_bytes().iter().copied().collect::<Box<_>>())
        .collect::<Box<_>>();
    let height = map.len();
    let width = map.first().map_or(0, |row| row.len());
    assert!(height > 0 && width > 0);
    assert!(map.iter().all(|row| row.len() == width));
    assert!(map.iter().all(|row| row.len() == width));

    loop {
        let mut actions = 0;

        for row in 0..height {
            for col in 0..width {
                if map[row][col] == b'.'
                    && let Some(tile) = deduce_tile(row, col, &map)
                {
                    map[row][col] = tile;
                    actions += 1;
                }
            }
        }

        if actions == 0 {
            break;
        }
    }

    // for row in &map {
    //     println!("{}", String::from_utf8_lossy(row));
    // }

    let mut result = 0;
    for row in 0..height {
        for col in 0..width {
            result += base_print_time(map[row][col]) * (1 + row + col * 1000);
        }
    }

    Ok(result)
}

fn base_print_time(tile: u8) -> usize {
    match tile {
        b'|' => 2,
        b'-' => 3,
        b'F' => 5,
        b'7' => 7,
        b'L' => 11,
        b'J' => 13,
        _ => 0,
    }
}

fn get_tile(row: usize, col: usize, map: &[Box<[u8]>]) -> Option<u8> {
    map.get(row).and_then(|r| r.get(col)).copied()
}

#[derive(Debug, PartialEq, Eq)]
enum State {
    Open,
    Blocked,
    Required,
}
use State::*;

fn check_above(row: usize, col: usize, map: &[Box<[u8]>]) -> State {
    if row == 0 {
        return Blocked;
    }
    match get_tile(row - 1, col, map) {
        Some(b'.') => Open,
        Some(b'|') | Some(b'F') | Some(b'7') => Required,
        Some(b'-') | Some(b'L') | Some(b'J') | Some(b'#') | None => Blocked,
        _ => panic!("Unexpected tile above at ({}, {})", row, col),
    }
}

fn check_below(row: usize, col: usize, map: &[Box<[u8]>]) -> State {
    match get_tile(row + 1, col, map) {
        Some(b'.') => Open,
        Some(b'|') | Some(b'L') | Some(b'J') => Required,
        Some(b'-') | Some(b'F') | Some(b'7') | Some(b'#') | None => Blocked,
        _ => panic!("Unexpected tile below at ({}, {})", row, col),
    }
}

fn check_left(row: usize, col: usize, map: &[Box<[u8]>]) -> State {
    if col == 0 {
        return Blocked;
    }
    match get_tile(row, col - 1, map) {
        Some(b'.') => Open,
        Some(b'-') | Some(b'L') | Some(b'F') => Required,
        Some(b'|') | Some(b'7') | Some(b'J') | Some(b'#') | None => Blocked,
        _ => panic!("Unexpected tile to the left at ({}, {})", row, col),
    }
}

fn check_right(row: usize, col: usize, map: &[Box<[u8]>]) -> State {
    match get_tile(row, col + 1, map) {
        Some(b'.') => Open,
        Some(b'-') | Some(b'7') | Some(b'J') => Required,
        Some(b'|') | Some(b'L') | Some(b'F') | Some(b'#') | None => Blocked,
        _ => panic!("Unexpected tile to the right at ({}, {})", row, col),
    }
}

fn deduce_tile(row: usize, col: usize, map: &[Box<[u8]>]) -> Option<u8> {
    let above = check_above(row, col, map);
    let below = check_below(row, col, map);
    let left = check_left(row, col, map);
    let right = check_right(row, col, map);

    match (above, below, left, right) {
        (_, Blocked, Blocked, Blocked)
        | (Blocked, _, Blocked, Blocked)
        | (Blocked, Blocked, _, Blocked)
        | (Blocked, Blocked, Blocked, _) => None,
        (Required, Required, _, _) | (_, _, Blocked, Blocked) => Some(b'|'),
        (_, _, Required, Required) | (Blocked, Blocked, _, _) => Some(b'-'),
        (Required, _, Required, _) | (_, Blocked, _, Blocked) => Some(b'J'),
        (Required, _, _, Required) | (_, Blocked, Blocked, _) => Some(b'L'),
        (_, Required, Required, _) | (Blocked, _, _, Blocked) => Some(b'7'),
        (_, Required, _, Required) | (Blocked, _, Blocked, _) => Some(b'F'),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../example.txt");

    #[test]
    fn example() {
        let result = solve(EXAMPLE).unwrap();
        assert_eq!(result, 1853455);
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
