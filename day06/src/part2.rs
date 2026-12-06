use pathfinding::directed::dijkstra::dijkstra;
use std::{collections::HashMap, str::FromStr};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Error parsing input: {0}")]
    ParsingError(#[from] std::num::ParseIntError),
    #[error("Node not found")]
    NotFound,
}

#[derive(Debug)]
struct Grid {
    nodes: HashMap<u16, Vec<u16>>,
}

#[derive(Debug)]
struct Diamond {
    distance: i32,
    center: (i32, i32),
}

pub fn solve(input: &str) -> Result<(i32, i32), Error> {
    find_node_position(input, 2026, &[(1, (47, 30)), (2, (29, 59)), (3, (56, 35))])
}

impl FromStr for Grid {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut nodes = HashMap::new();
        for line in s.lines() {
            let (id, others) = line.split_once('-').unwrap();
            let id = id.parse::<u16>()?;
            for other in others.split(',') {
                let other = other.parse::<u16>()?;
                nodes.entry(id).or_insert_with(Vec::new).push(other);
                nodes.entry(other).or_insert_with(Vec::new).push(id);
            }
        }
        Ok(Grid { nodes })
    }
}

impl Grid {
    fn successors(&self, id: &u16) -> Vec<(u16, i32)> {
        self.nodes
            .get(id)
            .map(|others| others.iter().map(|&other| (other, 1)).collect::<Vec<_>>())
            .unwrap_or_default()
    }

    fn distance(&self, start: u16, end: u16) -> Result<i32, Error> {
        let success = |id: &u16| *id == end;
        dijkstra(&start, |id| self.successors(id), success)
            .ok_or(Error::NotFound)
            .map(|(_, distance)| distance)
    }

    fn calculate_diamonds(
        &self,
        fixed_pos: &[(u16, (i32, i32))],
        target: u16,
    ) -> Result<Vec<Diamond>, Error> {
        fixed_pos
            .iter()
            .map(|&(id, pos)| {
                self.distance(id, target).map(|distance| Diamond {
                    distance,
                    center: pos,
                })
            })
            .collect::<Result<Vec<_>, _>>()
    }
}

fn find_node_position(
    input: &str,
    target: u16,
    fixed_pos: &[(u16, (i32, i32))],
) -> Result<(i32, i32), Error> {
    let grid = Grid::from_str(input)?;
    let mut fixed_pos = fixed_pos.to_vec();
    let mut diamonds = grid.calculate_diamonds(&fixed_pos, target)?;

    let mut results = intersections(&diamonds);

    while results.len() > 1 {
        for (&id, _) in grid
            .nodes
            .iter()
            .filter(|&(id, _)| *id != target && !fixed_pos.iter().any(|&(other, _)| other == *id))
        {
            let other_vectors = grid.calculate_diamonds(&fixed_pos, id)?;
            let other_result = intersections(&other_vectors);
            if other_result.len() == 1 {
                fixed_pos.push((id, other_result[0]));
                let dist = grid.distance(id, target)?;
                diamonds.push(Diamond {
                    distance: dist,
                    center: other_result[0],
                });
                results = intersections(&diamonds);
                break;
            }
        }
    }

    results.pop().ok_or(Error::NotFound)
}

fn distance(pos1: (i32, i32), pos2: (i32, i32)) -> i32 {
    pos1.0.abs_diff(pos2.0) as i32 + pos1.1.abs_diff(pos2.1) as i32
}

fn is_correct_distance(diamonds: &[Diamond], pos: (i32, i32)) -> bool {
    diamonds
        .iter()
        .all(|diamond| diamond.distance == distance(pos, diamond.center))
}

fn intersections(diamonds: &[Diamond]) -> Vec<(i32, i32)> {
    let mut result = Vec::new();
    if let Some(diamond) = diamonds.first() {
        for i in 0..diamond.distance {
            let ne_pos = (
                diamond.center.0 + diamond.distance - i,
                diamond.center.1 + i,
            );
            if is_correct_distance(&diamonds[1..], ne_pos) {
                result.push(ne_pos);
            }
            let se_pos = (
                diamond.center.0 - i,
                diamond.center.1 + diamond.distance - i,
            );
            if is_correct_distance(&diamonds[1..], se_pos) {
                result.push(se_pos);
            }
            let sw_pos = (
                diamond.center.0 - diamond.distance + i,
                diamond.center.1 - i,
            );
            if is_correct_distance(&diamonds[1..], sw_pos) {
                result.push(sw_pos);
            }
            let nw_pos = (
                diamond.center.0 + i,
                diamond.center.1 - diamond.distance + i,
            );
            if is_correct_distance(&diamonds[1..], nw_pos) {
                result.push(nw_pos);
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../example.txt");

    #[test]
    fn example() {
        let result =
            find_node_position(EXAMPLE, 7, &[(1, (11, 20)), (2, (10, 22)), (3, (12, 20))]).unwrap();
        assert_eq!(result, (12, 22));
    }

    #[cfg(input_txt)]
    #[cfg(part2_txt)]
    #[test]
    fn result() {
        let expected = include_str!("../part2.txt").trim();
        let result = solve(super::super::INPUT).unwrap();
        let result = format!("{},{}", result.0, result.1);
        assert_eq!(result, expected);
    }
}
