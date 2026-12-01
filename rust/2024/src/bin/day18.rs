use std::collections::VecDeque;
use std::fmt::Display;

fn main() {
    aoc::run(
        env!("CARGO_MANIFEST_DIR"),
        env!("CARGO_BIN_NAME"),
        part_1,
        part_2,
    );
}

const STEPS: [(isize, isize); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];

struct MemoryRegion {
    corrupted: Vec<Vec<bool>>,
}

impl MemoryRegion {
    fn new() -> Self {
        let size = if aoc::is_example() { 7 } else { 71 };
        Self {
            corrupted: vec![vec![false; size]; size],
        }
    }
    fn simulate(&mut self, algorithm: &[Position], n: usize) {
        for pos in &algorithm[..n] {
            self.corrupted[pos.y][pos.x] = true;
        }
    }
    fn open_neighbor(&self, position: Position, step: (isize, isize)) -> Option<Position> {
        let new_pos = position.step(step)?;
        let row = self.corrupted.get(new_pos.y)?;
        let is_corrupted = row.get(new_pos.x)?;
        (!is_corrupted).then_some(new_pos)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Position {
    x: usize,
    y: usize,
}

impl Position {
    fn step(&self, step: (isize, isize)) -> Option<Self> {
        let (dx, dy) = step;
        let x = self.x.checked_add_signed(dx)?;
        let y = self.y.checked_add_signed(dy)?;
        Some(Position { x, y })
    }
}

impl Display for Position {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

fn minimum_steps(region: &MemoryRegion) -> Option<u64> {
    let n = region.corrupted.len();
    let end = Position { x: n - 1, y: n - 1 };
    let mut visited = vec![vec![false; n]; n];

    let mut deque: VecDeque<(u64, Position)> = VecDeque::new();
    deque.push_back((0, Position { x: 0, y: 0 }));
    while let Some((distance, pos)) = deque.pop_front() {
        if visited[pos.y][pos.x] {
            continue;
        }
        if pos == end {
            return Some(distance);
        }
        visited[pos.y][pos.x] = true;
        for step in STEPS {
            let Some(neighbor) = region.open_neighbor(pos, step) else {
                continue;
            };
            deque.push_back((distance + 1, neighbor));
        }
    }
    None
}

fn first_blocking_byte(algorithm: &[Position]) -> Position {
    let mut lower: usize = 0;
    let mut upper = algorithm.len();

    while lower < upper {
        let mut region = MemoryRegion::new();
        let mid = (upper + lower) / 2;
        region.simulate(algorithm, mid);
        match minimum_steps(&region) {
            Some(_) => {
                lower = mid + 1;
            }
            None => {
                upper = mid;
            }
        }
    }
    algorithm[lower - 1]
}

fn parse(input: &str) -> Vec<Position> {
    input
        .lines()
        .map(|line| {
            let (x, y) = line
                .split_once(",")
                .expect("each line has a comma to split");
            let x = x.parse().expect("coordinates parse into usize");
            let y = y.parse().expect("coordinates parse into usize");
            Position { x, y }
        })
        .collect()
}

fn part_1(input: &str) -> u64 {
    let mut region = MemoryRegion::new();
    let algorithm = parse(input);
    let n = if aoc::is_example() { 12 } else { 1024 };
    region.simulate(&algorithm, n);
    let Some(min_steps) = minimum_steps(&region) else {
        eprintln!("could not find solution to part 1!");
        std::process::exit(1);
    };
    min_steps
}

fn part_2(input: &str) -> Position {
    let algorithm = parse(input);
    first_blocking_byte(&algorithm)
}
