use aoc::grid::{Dir4, Grid, Position, find_bytes};
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashSet, VecDeque},
    fmt,
};

fn main() {
    aoc::run(
        env!("CARGO_MANIFEST_DIR"),
        env!("CARGO_BIN_NAME"),
        part_1,
        part_2,
    );
}

#[derive(PartialEq, Copy, Clone)]
enum Cell {
    Path,
    Crystal,
    Shelter,
}

impl Cell {
    fn parse(byte: u8) -> Self {
        match byte {
            b'.' | b'@' => Self::Path,
            b'#' => Self::Crystal,
            b'S' => Self::Shelter,
            _ => {
                panic!(
                    "invalid byte found in input: {:?}. Expected '.', '@', '#', or 'S'.",
                    byte as char
                );
            }
        }
    }
}

impl fmt::Display for Cell {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let symbol = match self {
            Self::Path => '.',
            Self::Crystal => '#',
            Self::Shelter => 'S',
        };
        write!(f, "{symbol}")
    }
}

struct Region {
    grid: Grid<Cell>,
    distances: Grid<Option<usize>>,
    robots: Vec<Position>,
}

// A state of index positions for all robots in one region
type Node = Box<[usize]>;

impl Region {
    fn new(grid: Grid<Cell>, robots: Vec<Position>) -> Self {
        let distances = Self::shelter_distances(&grid);
        Self {
            grid,
            distances,
            robots,
        }
    }

    fn shelter_distances(grid: &Grid<Cell>) -> Grid<Option<usize>> {
        let mut distances: Grid<Option<usize>> = grid.full_like(None);
        let mut deque: VecDeque<Position> = VecDeque::new();

        let shelter_positions = grid
            .iter()
            .filter_map(|(pos, &cell)| (cell == Cell::Shelter).then_some(pos));

        for position in shelter_positions {
            distances[position] = Some(0);
            deque.push_back(position);
        }

        while let Some(position) = deque.pop_front() {
            let distance = distances[position].expect(
                "queued positions should have a distance written before being pushed to the queue",
            );
            let next = grid
                .neighbors4(position)
                .filter_map(|(neighbor, &cell)| (cell != Cell::Crystal).then_some(neighbor));
            for neighbor in next {
                if distances[neighbor].is_none() {
                    distances[neighbor] = Some(distance + 1);
                    deque.push_back(neighbor);
                }
            }
        }
        distances
    }

    fn total_steps(&self) -> Option<usize> {
        self.robots.iter().map(|&robot| self.distances[robot]).sum()
    }

    fn remaining_lower_bound(&self, node: &[usize]) -> Option<usize> {
        node.iter()
            .map(|&index| {
                let pos = self
                    .distances
                    .position_of(index)
                    .expect("node entries should be indices produced by Grid::index_of");
                self.distances[pos]
            })
            .try_fold(0, |acc, dist| Some(acc.max(dist?)))
    }

    fn broadcast_steps(&self) -> Option<usize> {
        let start: Node = self
            .robots
            .iter()
            .map(|&pos| {
                self.grid
                    .index_of(pos)
                    .expect("the start positions of the robots should be on the grid")
            })
            .collect();
        let remaining_steps = self.remaining_lower_bound(&start)?;
        let steps = 0;
        let score = steps + remaining_steps;

        let mut heap = BinaryHeap::new();
        heap.push(Reverse((score, steps, start)));

        let mut visited: HashSet<Node> = HashSet::new();

        while let Some(Reverse((score, steps, node))) = heap.pop() {
            if !visited.insert(node.clone()) {
                continue;
            }

            let remaining_steps = score - steps;
            if remaining_steps == 0 {
                return Some(steps);
            }
            heap.extend(Dir4::ALL.iter().filter_map(|&direction| {
                let moved = self.moved(&node, direction);
                let remaining_steps = self.remaining_lower_bound(&moved)?;
                let score = steps + 1 + remaining_steps;

                (!visited.contains(&moved)).then_some(Reverse((score, steps + 1, moved)))
            }));
        }
        None
    }

    fn moved(&self, node: &[usize], direction: Dir4) -> Node {
        node.iter()
            .map(|&index| {
                let position = self
                    .grid
                    .position_of(index)
                    .expect("node entries should be cell indices produced by Grid::index_of");
                let new_position = self
                    .grid
                    .get_relative(position, direction)
                    .filter(|&(_, &cell)| cell != Cell::Crystal)
                    .map(|(pos, _)| pos)
                    .unwrap_or(position);
                self.grid
                    .index_of(new_position)
                    .expect("the next positions should have valid indices")
            })
            .collect()
    }
}

fn parse(input: &str) -> Vec<Region> {
    input
        .split("\n\n")
        .map(|region| {
            let grid = Grid::parse(region, Cell::parse);
            let robots = find_bytes(region, b'@').collect();

            Region::new(grid, robots)
        })
        .collect()
}

fn part_1(input: &str) -> usize {
    let regions = parse(input);
    regions
        .iter()
        .map(|region| {
            region
                .total_steps()
                .expect("all robots should be able to get to a shelter")
        })
        .product()
}

fn part_2(input: &str) -> usize {
    let regions = parse(input);
    regions
        .iter()
        .map(|region| {
            region
                .broadcast_steps()
                .expect("all robots sould be able to get to a shelter")
        })
        .product()
}
