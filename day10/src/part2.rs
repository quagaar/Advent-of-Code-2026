use pathfinding::directed::astar::astar;
use std::fmt::Display;
use std::str::FromStr;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Invalid tile character")]
    InvalidTile(char),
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
    shelters: Box<[(usize, usize)]>,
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
    fn move_robot(
        &self,
        &(row, col): &(usize, usize),
        (diff_row, diff_col): (isize, isize),
    ) -> (usize, usize) {
        let new_row = row.wrapping_add_signed(diff_row);
        let new_col = col.wrapping_add_signed(diff_col);
        if self.0[new_row][new_col] == Tile::Crystal {
            (row, col)
        } else {
            (new_row, new_col)
        }
    }

    #[allow(clippy::type_complexity)]
    fn successors(&self, robots: &[(usize, usize)]) -> Vec<(Box<[(usize, usize)]>, usize)> {
        [(-1, 0), (1, 0), (0, -1), (0, 1)]
            .into_iter()
            .map(|diff| {
                robots
                    .iter()
                    .map(|robot| self.move_robot(robot, diff))
                    .collect::<Box<[(usize, usize)]>>()
            })
            .map(|new_robots| (new_robots, 1))
            .collect()
    }

    fn heuristic(&self, robots: &[(usize, usize)], shelters: &[(usize, usize)]) -> usize {
        robots
            .iter()
            .zip(shelters)
            .map(|(&(r_row, r_col), &(s_row, s_col))| r_row.abs_diff(s_row) + r_col.abs_diff(s_col))
            .max()
            .unwrap_or(0)
    }

    fn success(&self, robots: &[(usize, usize)]) -> bool {
        robots
            .iter()
            .all(|&(row, col)| self.0[row][col] == Tile::Shelter)
    }

    fn get_steps(&self, robots: Box<[(usize, usize)]>, shelters: &[(usize, usize)]) -> usize {
        astar(
            &robots,
            |pos| self.successors(pos),
            |pos| self.heuristic(pos, shelters),
            |pos| self.success(pos),
        )
        .unwrap()
        .1
    }
}

impl FromStr for Region {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut robot_start = Vec::new();
        let mut shelters = Vec::new();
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
                        if b == b'S' {
                            shelters.push((row, col));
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
            shelters: shelters.into(),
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
    region.map.get_steps(region.robots, &region.shelters)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../example.txt");

    #[test]
    fn example() {
        let result = solve(EXAMPLE).unwrap();
        assert_eq!(result, 21 * 16 * 34);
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
