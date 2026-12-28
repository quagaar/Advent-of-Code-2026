use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use thiserror::Error;

const RECURSION_LEVELS: u8 = 8;
const RECURSIVE_EXPANSION: u8 = 1;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Invalid room id: {0}")]
    InvalidRoomId(String),
    #[error("Missing map for room: {0}")]
    MissingMap(u8),
    #[error("No path found")]
    NoPath,
}

type RoomMap<'a> = HashMap<u8, Vec<&'a [u8]>>;
type Position = (i64, i64);
type Memo = HashMap<(u8, u8, Position), Vec<(Position, usize)>>;

struct Solver<'a> {
    recursion_levels: u8,
    recursive: RoomMap<'a>,
    mundane: RoomMap<'a>,
    height: usize,
    width: usize,
    tile_heights: Vec<usize>,
    tile_widths: Vec<usize>,
}

pub fn solve(input: &str) -> Result<usize, Error> {
    Solver::parse_input(input, RECURSION_LEVELS)?
        .shortest_distance()
        .ok_or(Error::NoPath)
}

impl<'a> Solver<'a> {
    fn parse_input(input: &'a str, recursion_levels: u8) -> Result<Self, Error> {
        let mut recursive = HashMap::new();
        let mut mundane = HashMap::new();
        for room in input.split("\n\n\n") {
            let mut sections = room.split("\n\n");
            if let Some(room_id) = sections
                .next()
                .and_then(|s| s.strip_circumfix("Room \"", "\":"))
            {
                if room_id.len() != 1 {
                    return Err(Error::InvalidRoomId(room_id.to_string()));
                }
                let room_id = *room_id
                    .as_bytes()
                    .first()
                    .ok_or_else(|| Error::InvalidRoomId(room_id.to_string()))?;
                recursive.insert(
                    room_id,
                    sections
                        .next()
                        .ok_or(Error::MissingMap(room_id))?
                        .lines()
                        .map(|line| line.as_bytes())
                        .collect::<Vec<_>>(),
                );
                mundane.insert(
                    room_id,
                    sections
                        .next()
                        .ok_or(Error::MissingMap(room_id))?
                        .lines()
                        .map(|line| line.as_bytes())
                        .collect::<Vec<_>>(),
                );
            }
        }
        let height = mundane.values().next().map(|room| room.len()).unwrap_or(0);
        let width = mundane
            .values()
            .next()
            .and_then(|room| room.first().map(|line| line.len()))
            .unwrap_or(0);
        let tile_heights = (0..=recursion_levels)
            .into_iter()
            .map(|i| height.pow((recursion_levels - i + 1).into()))
            .collect::<Vec<_>>();
        let tile_widths = (0..=recursion_levels)
            .into_iter()
            .map(|i| width.pow((recursion_levels - i + 1).into()))
            .collect::<Vec<_>>();
        Ok(Self {
            recursion_levels,
            recursive,
            mundane,
            height,
            width,
            tile_heights,
            tile_widths,
        })
    }

    fn successors(
        &self,
        room_id: u8,
        recursion_depth: u8,
        start: Position,
        memo: &mut Memo,
    ) -> Vec<(Position, usize)> {
        let key = (room_id, recursion_depth, start);
        if let Some(successors) = memo.get(&key) {
            successors.clone()
        } else if recursion_depth <= self.recursion_levels {
            if recursion_depth > RECURSIVE_EXPANSION {
                let successors = self.recursive_successors(room_id, recursion_depth, start, memo);
                memo.insert(key, successors.clone());
                successors
            } else {
                self.expanded_successors(room_id, recursion_depth, start, memo)
            }
        } else {
            let successors = self.mundane_successors(room_id, start);
            memo.insert(key, successors.clone());
            successors
        }
    }

    fn mundane_successors(&self, room_id: u8, start: Position) -> Vec<(Position, usize)> {
        let mut successors = Vec::new();
        if let Some(room) = self.mundane.get(&room_id) {
            let right = (self.width - 1) as i64;
            let bottom = (self.height - 1) as i64;
            let mut visited = HashMap::new();
            let mut next = VecDeque::from([(start, 0)]);
            while let Some((pos, distance)) = next.pop_front() {
                if let Some(old_distance) = visited.get(&pos)
                    && *old_distance <= distance
                {
                    continue;
                }
                visited.insert(pos, distance);
                if pos != start && (pos.0 == 0 || pos.0 == bottom || pos.1 == 0 || pos.1 == right) {
                    successors.push((pos, distance));
                }
                for &(dr, dc) in &[(0, 1), (1, 0), (0, -1), (-1, 0)] {
                    let new_pos = (pos.0 + dr, pos.1 + dc);
                    if new_pos.0 >= 0
                        && new_pos.1 >= 0
                        && let Some(row) = room.get(new_pos.0 as usize)
                        && let Some(&b'.') = row.get(new_pos.1 as usize)
                        && visited.get(&new_pos).is_none_or(|&d| d > distance + 1)
                    {
                        next.push_back((new_pos, distance + 1));
                    }
                }
            }
        }
        successors // Placeholder, actual mundane successor computation logic goes here
    }

    fn recursive_successors(
        &self,
        room_id: u8,
        recursion_depth: u8,
        start: Position,
        memo: &mut Memo,
    ) -> Vec<(Position, usize)> {
        let mut successors = Vec::new();
        if let Some(room) = self.recursive.get(&room_id)
            && let Some(tile_width) = self.tile_widths.get(recursion_depth as usize)
            && let Some(tile_height) = self.tile_heights.get(recursion_depth as usize)
        {
            let right = (tile_width * self.width - 1) as i64;
            let bottom = (tile_height * self.height - 1) as i64;
            let mut visited = HashSet::new();
            let mut next = BTreeSet::from([(0, start)]);
            while let Some((distance, pos)) = next.pop_first() {
                if visited.insert(pos) {
                    if pos != start
                        && (pos.0 == 0 || pos.0 == bottom || pos.1 == 0 || pos.1 == right)
                    {
                        successors.push((pos, distance));
                    }

                    let map_row = pos.0 as usize / tile_height;
                    let map_col = pos.1 as usize / tile_width;
                    if let Some(row) = room.get(map_row)
                        && let Some(next_room) = row.get(map_col)
                    {
                        let tile_row = pos.0 % *tile_height as i64;
                        let tile_col = pos.1 % *tile_width as i64;
                        let row_offset = (map_row * tile_height) as i64;
                        let col_offset = (map_col * tile_width) as i64;
                        for ((row, col), d) in self.successors(
                            *next_room,
                            recursion_depth + 1,
                            (tile_row, tile_col),
                            memo,
                        ) {
                            let nr = row + row_offset;
                            let nc = col + col_offset;
                            if nr > 0 && nr < bottom && nc > 0 && nc < right {
                                if row == 0 {
                                    next.insert((distance + d + 1, (nr - 1, nc)));
                                } else if col == 0 {
                                    next.insert((distance + d + 1, (nr, nc - 1)));
                                } else if row > col {
                                    next.insert((distance + d + 1, (nr + 1, nc)));
                                } else {
                                    next.insert((distance + d + 1, (nr, nc + 1)));
                                }
                            } else {
                                next.insert((distance + d, (nr, nc)));
                            }
                        }
                    }
                }
            }
        }
        successors
    }

    fn expanded_successors(
        &self,
        room_id: u8,
        recursion_depth: u8,
        start: Position,
        memo: &mut Memo,
    ) -> Vec<(Position, usize)> {
        if let Some(room) = self.recursive.get(&room_id)
            && let Some(tile_width) = self.tile_widths.get(recursion_depth as usize)
            && let Some(tile_height) = self.tile_heights.get(recursion_depth as usize)
        {
            let right = (tile_width * self.width - 1) as i64;
            let bottom = (tile_height * self.height - 1) as i64;
            let tile_right = (tile_width - 1) as i64;
            let tile_bottom = (tile_height - 1) as i64;
            let map_row = start.0 as usize / tile_height;
            let map_col = start.1 as usize / tile_width;
            if let Some(row) = room.get(map_row)
                && let Some(next_room) = row.get(map_col)
            {
                let tile_row = start.0 % *tile_height as i64;
                let tile_col = start.1 % *tile_width as i64;
                let row_offset = (map_row * tile_height) as i64;
                let col_offset = (map_col * tile_width) as i64;
                self.successors(*next_room, recursion_depth + 1, (tile_row, tile_col), memo)
                    .into_iter()
                    .map(|((row, col), distance)| {
                        let nr = row + row_offset;
                        let nc = col + col_offset;
                        if nr > 0 && nr < bottom && nc > 0 && nc < right {
                            if row == 0 {
                                ((nr - 1, nc), distance + 1)
                            } else if col == 0 {
                                ((nr, nc - 1), distance + 1)
                            } else if row == tile_bottom {
                                ((nr + 1, nc), distance + 1)
                            } else if col == tile_right {
                                ((nr, nc + 1), distance + 1)
                            } else {
                                ((nr, nc), distance)
                            }
                        } else {
                            ((nr, nc), distance)
                        }
                    })
                    .collect()
            } else {
                Vec::new()
            }
        } else {
            Vec::new()
        }
    }

    fn find_start_positions(
        &self,
        room_id: u8,
        recursion_depth: u8,
        memo: &mut Memo,
        positions_memo: &mut HashMap<(u8, u8), Vec<i64>>,
    ) -> Vec<i64> {
        if let Some(positions) = positions_memo.get(&(room_id, recursion_depth)) {
            positions.clone()
        } else {
            let mut positions = Vec::new();
            if recursion_depth <= self.recursion_levels {
                if let Some(room) = self.recursive.get(&room_id)
                    && let Some(tile_height) = self.tile_heights.get(recursion_depth as usize)
                {
                    let mut offset = 0;
                    for row in room.iter() {
                        if let Some(next_room) = row.first() {
                            positions.extend(
                                self.find_start_positions(
                                    *next_room,
                                    recursion_depth + 1,
                                    memo,
                                    positions_memo,
                                )
                                .into_iter()
                                .map(|pos| pos + offset),
                            );
                        }
                        offset += *tile_height as i64;
                    }
                }
            } else if let Some(room) = self.mundane.get(&room_id) {
                for (r, row) in room.iter().enumerate() {
                    if row.first() == Some(&b'.') {
                        positions.push(r as i64);
                    }
                }
            }
            if recursion_depth > RECURSIVE_EXPANSION {
                positions.retain(|pos| {
                    !self
                        .successors(room_id, recursion_depth, (*pos, 0), memo)
                        .is_empty()
                });
            }
            positions_memo
                .entry((room_id, recursion_depth))
                .or_insert(positions.clone());
            positions
        }
    }

    fn build_initial_states(
        &self,
        room_id: u8,
        recursion_depth: u8,
        memo: &mut Memo,
    ) -> BTreeSet<(usize, Position)> {
        let mut positions_memo = HashMap::new();
        self.find_start_positions(room_id, recursion_depth, memo, &mut positions_memo)
            .into_iter()
            .map(|pos| (0, (pos, 0)))
            .collect()
    }

    fn shortest_distance(&self) -> Option<usize> {
        if let Some(tile_width) = self.tile_widths.first()
            && let Some(tile_height) = self.tile_heights.first()
            && let Some(room) = self.recursive.get(&b'T')
        {
            let right = (tile_width * self.width - 1) as i64;
            let bottom = (tile_height * self.height - 1) as i64;
            let tile_right = (tile_width - 1) as i64;
            let tile_bottom = (tile_height - 1) as i64;
            let mut min_col = 0;
            let mut visited = HashSet::new();
            let mut memo = Memo::new();
            let mut next = self.build_initial_states(b'T', 0, &mut memo);
            // dbg!(next.len());
            let cleanup_interval = 1000000usize;
            let mut cleanup_counter = cleanup_interval;
            while let Some((distance, pos)) = next.pop_first() {
                if pos.1 == right {
                    return Some(distance);
                }
                match cleanup_counter.checked_sub(1) {
                    Some(new_counter) => cleanup_counter = new_counter,
                    None => {
                        cleanup_counter = cleanup_interval;
                        let new_min = next.iter().fold(pos.1, |acc, (_, (_, col))| acc.min(*col));
                        if new_min > min_col {
                            min_col = new_min;
                            visited.retain(|&(_, col)| col >= min_col);
                        }
                    }
                }
                if pos.1 >= min_col && visited.insert(pos) {
                    let map_row = pos.0 as usize / tile_height;
                    let map_col = pos.1 as usize / tile_width;
                    if let Some(row) = room.get(map_row)
                        && let Some(next_room) = row.get(map_col)
                    {
                        let tile_row = pos.0 % *tile_height as i64;
                        let tile_col = pos.1 % *tile_width as i64;
                        let row_offset = (map_row * tile_height) as i64;
                        let col_offset = (map_col * tile_width) as i64;
                        for ((row, col), d) in
                            self.successors(*next_room, 1, (tile_row, tile_col), &mut memo)
                        {
                            let nr = row + row_offset;
                            let nc = col + col_offset;
                            if nr > 0 && nr < bottom && nc > 0 && nc < right {
                                if row == 0 {
                                    next.insert((distance + d + 1, (nr - 1, nc)));
                                } else if col == 0 {
                                    next.insert((distance + d + 1, (nr, nc - 1)));
                                } else if row == tile_bottom {
                                    next.insert((distance + d + 1, (nr + 1, nc)));
                                } else if col == tile_right {
                                    next.insert((distance + d + 1, (nr, nc + 1)));
                                } else {
                                    next.insert((distance + d, (nr, nc)));
                                }
                            } else {
                                next.insert((distance + d, (nr, nc)));
                            }
                        }
                    }
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../example.txt");

    #[test]
    fn simplified_example() {
        let result = Solver::parse_input(EXAMPLE, 0)
            .unwrap()
            .shortest_distance()
            .unwrap();
        assert_eq!(result, 40);
    }

    #[test]
    fn full_example() {
        let result = solve(EXAMPLE).unwrap();
        assert_eq!(result, 19472200);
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
