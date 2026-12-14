use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, VecDeque},
    convert::identity,
};

use aoc::grid::{Dir4, Grid, Position};

fn main() {
    aoc::run(
        env!("CARGO_MANIFEST_DIR"),
        env!("CARGO_BIN_NAME"),
        part_1,
        part_2,
    );
}

// 4x4 array of endpoint distances to other endpoints
// None = unreachable
type Distances = [[Option<u64>; 4]; 4];

type Node = (Position, Dir4);

struct Room {
    mundane: Grid<bool>,
    recursive: Grid<u8>,
}

impl Room {
    fn mundane_distances(&self) -> Distances {
        let openings: [Position; 4] = Dir4::ALL.map(|dir| opening(&self.mundane, dir));
        let mut distances = [[None; 4]; 4];

        for (idx, &pos) in openings.iter().enumerate() {
            let mut deque = VecDeque::from([(pos, 0_u64)]);
            let mut pos_dist: Grid<Option<u64>> = self.mundane.full_like(None);
            pos_dist[pos] = Some(0);

            while let Some((position, dist)) = deque.pop_front() {
                let valid_neighbors = self
                    .mundane
                    .neighbors4(position)
                    .filter_map(|(neighbor, &free)| free.then_some(neighbor));
                for neighbor in valid_neighbors {
                    if pos_dist[neighbor].is_none() {
                        pos_dist[neighbor] = Some(dist + 1);
                        deque.push_back((neighbor, dist + 1));
                    }
                }
            }
            distances[idx] = openings.map(|opening_pos| pos_dist[opening_pos]);
        }
        distances
    }

    fn recursive_distances(&self, inner_distances: &HashMap<u8, Distances>) -> Distances {
        let openings: [Node; 4] = Dir4::ALL.map(|dir| (opening(&self.recursive, dir), dir));
        let mut distances = [[None; 4]; 4];

        for (idx, &(start_pos, start_dir)) in openings.iter().enumerate() {
            let mut heap: BinaryHeap<Reverse<(u64, Node)>> = BinaryHeap::new();

            // shortest distance found so far from the start to each node
            let mut pos_dist: Grid<[Option<u64>; 4]> = self.recursive.full_like([None; 4]);
            pos_dist[start_pos][start_dir as usize] = Some(0);
            heap.push(Reverse((0, (start_pos, start_dir))));

            while let Some(Reverse((dist, (position, dir)))) = heap.pop() {
                let current_dist = pos_dist[position][dir as usize];
                if current_dist.is_some_and(|d| d < dist) {
                    continue;
                }
                let current_room = self.recursive[position];
                let current_room_distances = inner_distances[&current_room][dir as usize];

                let nodes: [Option<(Node, u64)>; 4] = Dir4::ALL.map(|next_dir| {
                    if next_dir == dir {
                        let next_room = self.recursive.step(position, dir);
                        next_room.map(|room| ((room, dir.opposite()), dist + 1))
                    } else {
                        let side_distance = current_room_distances[next_dir as usize];
                        side_distance.map(|side_dist| ((position, next_dir), dist + side_dist))
                    }
                });

                for ((node_pos, node_dir), node_dist) in nodes.into_iter().flatten() {
                    let current_dist = &mut pos_dist[node_pos][node_dir as usize];
                    if current_dist.is_none_or(|d| node_dist < d) {
                        heap.push(Reverse((node_dist, (node_pos, node_dir))));
                        *current_dist = Some(node_dist);
                    }
                }
            }
            distances[idx] =
                openings.map(|(open_pos, open_dir)| pos_dist[open_pos][open_dir as usize]);
        }
        distances
    }
}

fn opening<T>(grid: &Grid<T>, dir: Dir4) -> Position {
    // Based on input, assumption holds that each mundane grid has one opening
    // on each edge, at the middle index of that edge.
    let width = grid.width();
    let height = grid.height();
    match dir {
        Dir4::North => Position {
            row: 0,
            col: width / 2,
        },
        Dir4::East => Position {
            row: height / 2,
            col: width - 1,
        },
        Dir4::South => Position {
            row: height - 1,
            col: width / 2,
        },
        Dir4::West => Position {
            row: height / 2,
            col: 0,
        },
    }
}

fn parse(input: &str) -> HashMap<u8, Room> {
    input
        .split("\n\n\n")
        .map(|room| {
            let (header, rest) = room
                .split_once("\n\n")
                .expect("each room header should be separated from the rooms by a blank line");

            let room_id = header
                .strip_prefix("Room \"")
                .expect("each header line starts with 'Room \"'")
                .strip_suffix("\":")
                .expect("each header line ends with '\":'")
                .bytes()
                .next()
                .expect("each room id should be one character");

            let (recursive, mundane) = rest
                .split_once("\n\n")
                .expect("the recursive and mundane maps should be separated by a blank line");

            let recursive = Grid::parse(recursive, identity);
            let mundane = Grid::parse(mundane, parse_mundane);

            (room_id, Room { recursive, mundane })
        })
        .collect()
}

fn next_level(
    rooms: &HashMap<u8, Room>,
    inner_distances: &HashMap<u8, Distances>,
) -> HashMap<u8, Distances> {
    rooms
        .iter()
        .map(|(&key, room)| (key, room.recursive_distances(inner_distances)))
        .collect()
}

fn distances_at_level(rooms: &HashMap<u8, Room>, level: usize) -> HashMap<u8, Distances> {
    let mundane = rooms
        .iter()
        .map(|(&key, room)| (key, room.mundane_distances()))
        .collect();
    (0..level).fold(mundane, |acc, _| next_level(rooms, &acc))
}

fn parse_mundane(byte: u8) -> bool {
    match byte {
        b'#' => false,
        b'.' => true,
        _ => {
            panic!(
                "Unexpected character in mundane room map: {}. Expected '#' or '.'.",
                byte as char
            );
        }
    }
}

const RECURSIVE_LEVELS: usize = 9;
const ANSWER_ROOM: u8 = b'T';

fn west_to_east(room: u8, room_distances: &HashMap<u8, Distances>) -> Option<u64> {
    room_distances[&room][Dir4::West as usize][Dir4::East as usize]
}

fn part_1(input: &str) -> u64 {
    let rooms = parse(input);
    let distances = distances_at_level(&rooms, RECURSIVE_LEVELS);
    west_to_east(ANSWER_ROOM, &distances)
        .expect("there should be a distance between the west and east openings of the grid")
}

fn part_2(_input: &str) -> &'static str {
    "There was no part 2 on day 12!"
}
