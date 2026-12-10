use std::{fmt::Display, str::FromStr};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Invalid tile byte")]
    InvalidTile,
    #[error("Error parsing input: {0}")]
    ParsingError(#[from] std::num::ParseIntError),
    #[error("Trace could not be completed")]
    TraceIncomplete,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Empty,
    Vertical,
    Horizontal,
    Corner7,
    CornerL,
    CornerJ,
    CornerF,
    Blocked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EdgeState {
    Open,
    Blocked,
    Required,
}
use EdgeState::*;

use crate::part2::Direction::Up;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}
use Direction::*;

#[derive(Debug)]
struct TileMap(Box<[Box<[Tile]>]>);

impl Tile {
    const fn base_print_time(&self) -> usize {
        match self {
            Tile::Vertical => 2,
            Tile::Horizontal => 3,
            Tile::CornerF => 5,
            Tile::Corner7 => 7,
            Tile::CornerL => 11,
            Tile::CornerJ => 13,
            _ => 0,
        }
    }
}

impl TryFrom<u8> for Tile {
    type Error = Error;

    fn try_from(byte: u8) -> Result<Self, Self::Error> {
        match byte {
            b'.' => Ok(Tile::Empty),
            b'|' => Ok(Tile::Vertical),
            b'-' => Ok(Tile::Horizontal),
            b'7' => Ok(Tile::Corner7),
            b'L' => Ok(Tile::CornerL),
            b'J' => Ok(Tile::CornerJ),
            b'F' => Ok(Tile::CornerF),
            b'#' => Ok(Tile::Blocked),
            _ => Err(Error::InvalidTile),
        }
    }
}

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Tile::Empty => write!(f, "."),
            Tile::Vertical => write!(f, "\u{2503}"),
            Tile::Horizontal => write!(f, "\u{2501}"),
            Tile::Corner7 => write!(f, "\u{2513}"),
            Tile::CornerL => write!(f, "\u{2517}"),
            Tile::CornerJ => write!(f, "\u{251b}"),
            Tile::CornerF => write!(f, "\u{250f}"),
            Tile::Blocked => write!(f, "\u{26a0}"),
        }
    }
}

impl TileMap {
    fn height(&self) -> usize {
        self.0.len()
    }

    fn width(&self) -> usize {
        self.0.first().map_or(0, |row| row.len())
    }

    fn get(&self, row: usize, col: usize) -> Option<Tile> {
        self.0.get(row).and_then(|r| r.get(col)).copied()
    }

    fn set(&mut self, row: usize, col: usize, tile: Tile) -> bool {
        if let Some(r) = self.0.get_mut(row)
            && let Some(c) = r.get_mut(col)
        {
            *c = tile;
            return true;
        }
        false
    }

    fn above_edge(&self, row: usize, col: usize) -> EdgeState {
        if row == 0 {
            Blocked
        } else {
            match self.get(row - 1, col) {
                Some(Tile::Empty) => Open,
                Some(Tile::Vertical) | Some(Tile::CornerF) | Some(Tile::Corner7) => Required,
                Some(Tile::Horizontal)
                | Some(Tile::CornerL)
                | Some(Tile::CornerJ)
                | Some(Tile::Blocked)
                | None => Blocked,
            }
        }
    }

    fn below_edge(&self, row: usize, col: usize) -> EdgeState {
        match self.get(row + 1, col) {
            Some(Tile::Empty) => Open,
            Some(Tile::Vertical) | Some(Tile::CornerL) | Some(Tile::CornerJ) => Required,
            Some(Tile::Horizontal)
            | Some(Tile::CornerF)
            | Some(Tile::Corner7)
            | Some(Tile::Blocked)
            | None => Blocked,
        }
    }

    fn left_edge(&self, row: usize, col: usize) -> EdgeState {
        if col == 0 {
            Blocked
        } else {
            match self.get(row, col - 1) {
                Some(Tile::Empty) => Open,
                Some(Tile::Horizontal) | Some(Tile::CornerL) | Some(Tile::CornerF) => Required,
                Some(Tile::Vertical) | Some(Tile::CornerJ) | Some(Tile::Corner7)
                | Some(Tile::Blocked) | None => Blocked,
            }
        }
    }

    fn right_edge(&self, row: usize, col: usize) -> EdgeState {
        match self.get(row, col + 1) {
            Some(Tile::Empty) => Open,
            Some(Tile::Horizontal) | Some(Tile::CornerJ) | Some(Tile::Corner7) => Required,
            Some(Tile::Vertical) | Some(Tile::CornerL) | Some(Tile::CornerF)
            | Some(Tile::Blocked) | None => Blocked,
        }
    }

    fn get_edges(&self, row: usize, col: usize) -> (EdgeState, EdgeState, EdgeState, EdgeState) {
        let above = self.above_edge(row, col);
        let below = self.below_edge(row, col);
        let left = self.left_edge(row, col);
        let right = self.right_edge(row, col);
        (above, below, left, right)
    }

    fn deduce_tile(&self, row: usize, col: usize) -> Option<Tile> {
        match self.get_edges(row, col) {
            (_, Blocked, Blocked, Blocked)
            | (Blocked, _, Blocked, Blocked)
            | (Blocked, Blocked, _, Blocked)
            | (Blocked, Blocked, Blocked, _) => None,
            (Required, Required, _, _) | (_, _, Blocked, Blocked) => Some(Tile::Vertical),
            (_, _, Required, Required) | (Blocked, Blocked, _, _) => Some(Tile::Horizontal),
            (Required, _, Required, _) | (_, Blocked, _, Blocked) => Some(Tile::CornerJ),
            (Required, _, _, Required) | (_, Blocked, Blocked, _) => Some(Tile::CornerL),
            (_, Required, Required, _) | (Blocked, _, _, Blocked) => Some(Tile::Corner7),
            (_, Required, _, Required) | (Blocked, _, Blocked, _) => Some(Tile::CornerF),
            _ => None,
        }
    }

    fn deduce_traces(&mut self) {
        let height = self.height();
        let width = self.width();
        loop {
            let mut actions = 0;

            for row in 0..height {
                for col in 0..width {
                    if self.get(row, col) == Some(Tile::Empty)
                        && let Some(tile) = self.deduce_tile(row, col)
                    {
                        self.set(row, col, tile);
                        actions += 1;
                    }
                }
            }

            if actions == 0 {
                break;
            }
        }
    }

    fn follow_trace(
        &self,
        row: usize,
        col: usize,
        direction: Direction,
    ) -> Option<(usize, usize, Direction)> {
        let mut row = row;
        let mut col = col;
        let mut direction = direction;

        loop {
            match direction {
                Up => row = row.checked_sub(1)?,
                Down => row += 1,
                Left => col = col.checked_sub(1)?,
                Right => col += 1,
            }

            match self.get(row, col) {
                Some(Tile::Empty) => return Some((row, col, direction)),
                Some(Tile::Blocked) => return None,
                Some(Tile::Horizontal) => match direction {
                    Up => return None,
                    Down => return None,
                    Left => (),
                    Right => (),
                },
                Some(Tile::Vertical) => match direction {
                    Up => (),
                    Down => (),
                    Left => return None,
                    Right => return None,
                },
                Some(Tile::CornerJ) => match direction {
                    Up => return None,
                    Down => direction = Left,
                    Left => return None,
                    Right => direction = Up,
                },
                Some(Tile::CornerL) => match direction {
                    Up => return None,
                    Down => direction = Right,
                    Left => direction = Up,
                    Right => return None,
                },
                Some(Tile::Corner7) => match direction {
                    Up => direction = Left,
                    Down => return None,
                    Left => return None,
                    Right => direction = Down,
                },
                Some(Tile::CornerF) => match direction {
                    Up => direction = Right,
                    Down => return None,
                    Left => direction = Down,
                    Right => return None,
                },
                None => return None,
            };

            if row == 0 && col == 0 {
                return None;
            }
        }
    }

    fn tile_can_fit(&self, row: usize, col: usize, tile: Tile) -> bool {
        let (above, bellow, left, right) = self.get_edges(row, col);
        match tile {
            Tile::Vertical => {
                left != Required && right != Required && above != Blocked && bellow != Blocked
            }
            Tile::Horizontal => {
                above != Required && bellow != Required && left != Blocked && right != Blocked
            }
            Tile::CornerJ => {
                right != Required && bellow != Required && left != Blocked && above != Blocked
            }
            Tile::CornerL => {
                left != Required && bellow != Required && right != Blocked && above != Blocked
            }
            Tile::Corner7 => {
                right != Required && above != Required && left != Blocked && bellow != Blocked
            }
            Tile::CornerF => {
                left != Required && above != Required && right != Blocked && bellow != Blocked
            }
            _ => false,
        }
    }

    fn complete_trace(&mut self, row: usize, col: usize, direction: Direction) -> bool {
        if let Some((row, col, direction)) = self.follow_trace(row, col, direction) {
            let mut tile = if direction == Direction::Up || direction == Direction::Down {
                Tile::Vertical
            } else {
                Tile::Horizontal
            };
            if self.tile_can_fit(row, col, tile) {
                self.0[row][col] = tile;
                if self.complete_trace(row, col, direction) {
                    return true;
                }
            }

            let mut new_direction;
            (tile, new_direction) = match direction {
                Up => (Tile::Corner7, Left),
                Down => (Tile::CornerL, Right),
                Right => (Tile::Corner7, Down),
                Left => (Tile::CornerL, Up),
            };
            if self.tile_can_fit(row, col, tile) {
                self.0[row][col] = tile;
                if self.complete_trace(row, col, new_direction) {
                    return true;
                }
            }

            (tile, new_direction) = match direction {
                Up => (Tile::CornerF, Right),
                Down => (Tile::CornerJ, Left),
                Right => (Tile::CornerJ, Up),
                Left => (Tile::CornerF, Down),
            };
            if self.tile_can_fit(row, col, tile) {
                self.0[row][col] = tile;
                if self.complete_trace(row, col, new_direction) {
                    return true;
                }
            }

            self.0[row][col] = Tile::Empty;
            false
        } else {
            // Check if we are complete
            self.0
                .iter()
                .all(|row| row.iter().all(|&tile| tile != Tile::Empty))
        }
    }

    fn calculate_print_time(&self) -> usize {
        self.0
            .iter()
            .enumerate()
            .flat_map(|(row, data)| {
                data.iter()
                    .enumerate()
                    .map(move |(col, &tile)| tile.base_print_time() * (1 + row + col * 1000))
            })
            .sum()
    }
}

impl FromStr for TileMap {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let map = s
            .trim()
            .lines()
            .map(|line| {
                line.as_bytes()
                    .iter()
                    .copied()
                    .map(Tile::try_from)
                    .collect::<Result<Box<_>, _>>()
            })
            .collect::<Result<Box<_>, _>>()?;
        Ok(TileMap(map))
    }
}

impl Display for TileMap {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in &self.0 {
            for &tile in row {
                write!(f, "{}", tile)?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

pub fn solve(input: &str) -> Result<usize, Error> {
    let mut map = TileMap::from_str(input)?;

    map.deduce_traces();

    if map.complete_trace(0, 0, Direction::Right) {
        #[cfg(debug_assertions)]
        println!("{}", map);

        Ok(map.calculate_print_time())
    } else {
        println!("{}", map);

        Err(Error::TraceIncomplete)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../example.txt");

    #[test]
    fn example() {
        let result = solve(EXAMPLE).unwrap();
        assert_eq!(result, 2663193);
    }

    #[cfg(input_txt)]
    #[cfg(part2_txt)]
    #[ignore = "far too slow"]
    fn result() {
        let expected = include_str!("../part2.txt").trim().parse().unwrap();
        let result = solve(super::super::INPUT).unwrap();
        assert_eq!(result, expected);
    }
}
