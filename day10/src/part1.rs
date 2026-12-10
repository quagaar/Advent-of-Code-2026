use pathfinding::directed::dijkstra::dijkstra;
use std::fmt::Display;
use std::str::FromStr;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Invalid tile character")]
    InvalidTile(char),
    #[error("Error parsing input: {0}")]
    ParsingError(#[from] std::num::ParseIntError),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Path,
    Crystal,
    Shelter,
}

#[derive(Debug)]
struct TileMap(Box<[Box<[Tile]>]>);

struct Region {
    map: TileMap,
    robots: Box<[(usize, usize)]>,
}

impl TryFrom<u8> for Tile {
    type Error = Error;

    fn try_from(byte: u8) -> Result<Self, Self::Error> {
        match byte {
            b'@' | // Robot starts on a path
            b'.' => Ok(Tile::Path),
            b'#' => Ok(Tile::Crystal),
            b'S' => Ok(Tile::Shelter),
            _ => Err(Error::InvalidTile(byte as char)),
        }
    }
}

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Tile::Path => write!(f, "."),
            Tile::Crystal => write!(f, "\u{2593}"),
            Tile::Shelter => write!(f, "\u{2302}"),
        }
    }
}

impl TileMap {
    fn successors(&self, &(row, col): &(usize, usize)) -> Vec<((usize, usize), usize)> {
        let mut result = Vec::new();
        if self.0[row - 1][col] != Tile::Crystal {
            result.push(((row - 1, col), 1));
        }
        if self.0[row + 1][col] != Tile::Crystal {
            result.push(((row + 1, col), 1));
        }
        if self.0[row][col + 1] != Tile::Crystal {
            result.push(((row, col + 1), 1));
        }
        if self.0[row][col - 1] != Tile::Crystal {
            result.push(((row, col - 1), 1));
        }
        result
    }

    fn success(&self, &(row, col): &(usize, usize)) -> bool {
        self.0[row][col] == Tile::Shelter
    }

    fn get_steps(&self, start: (usize, usize)) -> usize {
        dijkstra(&start, |pos| self.successors(pos), |pos| self.success(pos))
            .unwrap()
            .1
    }
}

impl FromStr for Region {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut robot_start = Vec::new();
        let rows: Result<Vec<_>, _> = s
            .lines()
            .enumerate()
            .map(|(row, line)| {
                let tiles: Result<Vec<_>, _> = line
                    .bytes()
                    .enumerate()
                    .map(|(col, b)| {
                        if b == b'@' {
                            robot_start.push((row, col));
                        }
                        Tile::try_from(b)
                    })
                    .collect();
                tiles.map(|v| v.into_boxed_slice())
            })
            .collect();
        let map = TileMap(rows?.into_boxed_slice());
        Ok(Region {
            map,
            robots: robot_start.into(),
        })
    }
}

impl Display for Region {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (row, data) in self.map.0.iter().enumerate() {
            for (col, &tile) in data.iter().enumerate() {
                if self.robots.contains(&(row, col)) {
                    write!(f, "\u{235d}")?;
                } else {
                    write!(f, "{}", tile)?;
                }
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

pub fn solve(input: &str) -> Result<usize, Error> {
    input
        .split("\n\n")
        .map(|s| Region::from_str(s).map(minimum_steps))
        .product()
}

fn minimum_steps(region: Region) -> usize {
    region
        .robots
        .into_iter()
        .map(|start| region.map.get_steps(start))
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../example.txt");

    #[test]
    fn example() {
        let result = solve(EXAMPLE).unwrap();
        assert_eq!(result, 48384);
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
