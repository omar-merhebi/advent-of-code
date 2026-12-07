use aoc::grid::Offset;
use aoc::is_example;
use itertools::Itertools;
use std::collections::VecDeque;

fn main() {
    aoc::run(
        env!("CARGO_MANIFEST_DIR"),
        env!("CARGO_BIN_NAME"),
        part_1,
        part_2,
    );
}

const EXAMPLE_ANCHORS: [Offset; 3] = [
    Offset { row: 11, col: 20 }, // id = 1
    Offset { row: 10, col: 22 }, // id = 2
    Offset { row: 12, col: 20 }, // id = 3
];

const INPUT_ANCHORS: [Offset; 3] = [
    Offset { row: 47, col: 30 }, // id = 1
    Offset { row: 29, col: 59 }, // id = 2
    Offset { row: 56, col: 35 }, // id = 3
];

fn parse(input: &str) -> Vec<Vec<usize>> {
    // creates an outer vec and inner vec. The inner vec contains
    // the connections that the current index of the outer vec has
    let mut connections = Vec::new();
    for line in input.lines() {
        let (id, connects_to) = line
            .split_once("-")
            .expect("each line in the input should have an id and a '-' delimiter");

        let id = id
            .parse::<usize>()
            .expect("each light should have an id that fits in usize");
        let connects_to: Vec<usize> = connects_to
            .split(",")
            .map(|id| {
                id.parse()
                    .expect("each light should have an id that fits in usize")
            })
            .collect();

        // grow the outer vec if the current id exceeds its maximum index or any of the connects_to ids
        // exceed the current maximum index;
        let max_id = [connects_to.iter().max().copied().unwrap_or(0), id]
            .iter()
            .max()
            .copied()
            .unwrap_or(0);
        if connections.len() <= max_id {
            connections.resize(max_id + 1, Vec::new());
        }

        // Assumes that links are only listed once in the input.
        // This is true for my input.
        connections[id].extend(&connects_to);

        for connection_id in connects_to {
            connections[connection_id].push(id);
        }
    }
    connections
}

fn find_corners(connections: &[Vec<usize>]) -> [usize; 4] {
    let result: Vec<usize> = connections
        .iter()
        .enumerate()
        .filter_map(|(id, connects_to)| {
            if connects_to.len() == 2 {
                Some(id)
            } else {
                None
            }
        })
        .collect();
    result
        .try_into()
        .expect("the input grid should have exactly four corners")
}

struct CoordinateFrame {
    distances_to_origin: Vec<usize>,
    distances_to_adjacent: Vec<usize>,
    edge_distance: usize,
}

impl CoordinateFrame {
    fn new(connections: &[Vec<usize>]) -> Self {
        let corners = find_corners(connections);

        let origin = corners[0];
        let distances_to_origin = calculate_distances(connections, origin);

        let adjacent_corner = corners
            .iter()
            .skip(1)
            .min_by_key(|&&candidate| distances_to_origin[candidate])
            .copied()
            .expect("corners remain after skip(1)");

        let edge_distance = distances_to_origin[adjacent_corner];
        let distances_to_adjacent = calculate_distances(connections, adjacent_corner);

        Self {
            distances_to_origin,
            distances_to_adjacent,
            edge_distance,
        }
    }

    fn grid_position(&self, id: usize) -> Offset {
        // formulas & vars:
        // dO = distance to origin (oriented as top-left)
        // dA = distance to the adjacent corner (oriented as top-right)
        // r = row idx
        // c = col idx
        // dE = self.edge_distance (the distance between the two adjacent corners)

        // r + c = dO
        // r + dE - c = dA

        // r = dO - c
        // c = (dO + dE - dA) / 2

        let dist_to_origin = self.distances_to_origin[id];
        let dist_to_adj = self.distances_to_adjacent[id];

        let col = (dist_to_origin + self.edge_distance - dist_to_adj) / 2;
        let row = dist_to_origin - col;
        Offset {
            row: isize::try_from(row).expect("the row values should fit in isize"),
            col: isize::try_from(col).expect("the col values should fit in isize"),
        }
    }
}

fn calculate_distances(connections: &[Vec<usize>], start: usize) -> Vec<usize> {
    let mut deque: VecDeque<usize> = VecDeque::from([start]);
    let mut visited = vec![false; connections.len()];
    let mut result = vec![0; connections.len()];
    visited[start] = true;

    while let Some(id) = deque.pop_front() {
        let connects_to = &connections[id];
        for connection in connects_to {
            if visited[*connection] {
                continue;
            }
            visited[*connection] = true;
            deque.push_back(*connection);
            result[*connection] = result[id] + 1;
        }
    }
    result
}

fn find_center(connections: &[Vec<usize>]) -> usize {
    let frame = CoordinateFrame::new(connections);
    frame
        .distances_to_adjacent
        .iter()
        .enumerate()
        .skip(1)
        .filter_map(|(d, adj_distance)| {
            if frame.distances_to_origin[d] == frame.edge_distance
                && frame.distances_to_origin[d] == *adj_distance
            {
                Some(d)
            } else {
                None
            }
        })
        .next()
        .expect("there is a light whose distance from two adjacent corners is edge_distance away")
}

struct Transform {
    flip: bool,
    quarter_turns: usize,
    shift: Offset,
}

impl Transform {
    fn new(frame: &CoordinateFrame, anchors: [Offset; 3]) -> Self {
        let anchors_current_pos: [Offset; 3] = [1, 2, 3].map(|id| frame.grid_position(id));

        for flip in [false, true] {
            for quarter_turns in 0..4 {
                let candidate_positions =
                    anchors_current_pos.map(|offset| Self::orient(offset, flip, quarter_turns));
                if let Ok(shift) = candidate_positions
                    .into_iter()
                    .zip(anchors)
                    .map(|(candidate, target)| target - candidate)
                    .all_equal_value()
                {
                    return Transform {
                        flip,
                        quarter_turns,
                        shift,
                    };
                }
            }
        }
        panic!("could not find a flip/rotation combo that aligns the points!")
    }

    fn orient(offset: Offset, flip: bool, quarter_turns: usize) -> Offset {
        if flip {
            offset.flip_horizontal().rotate_right_by(quarter_turns)
        } else {
            offset.rotate_right_by(quarter_turns)
        }
    }

    fn apply(&self, position: Offset) -> Offset {
        let new_pos = Self::orient(position, self.flip, self.quarter_turns);
        new_pos + self.shift
    }
}

fn find_coordinates(connections: &[Vec<usize>], anchors: [Offset; 3], id: usize) -> Offset {
    let frame = CoordinateFrame::new(connections);
    let transform = Transform::new(&frame, anchors);
    let id_position = frame.grid_position(id);
    transform.apply(id_position)
}

fn part_1(input: &str) -> usize {
    let connections = parse(input);
    find_center(&connections)
}

fn part_2(input: &str) -> String {
    let connections = parse(input);
    let id = if is_example() { 7 } else { 2026 };
    let anchors = if is_example() {
        EXAMPLE_ANCHORS
    } else {
        INPUT_ANCHORS
    };
    let coords = find_coordinates(&connections, anchors, id);
    format!("{},{}", coords.row, coords.col)
}
