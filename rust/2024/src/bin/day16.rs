use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};

fn main() {
    aoc::run(
        env!("CARGO_MANIFEST_DIR"),
        env!("CARGO_BIN_NAME"),
        part_1,
        part_2,
    );
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
enum Direction {
    North,
    East,
    South,
    West,
}

impl Direction {
    fn step(self) -> (isize, isize) {
        match self {
            Direction::North => (-1, 0),
            Direction::East => (0, 1),
            Direction::South => (1, 0),
            Direction::West => (0, -1),
        }
    }

    fn turn_left(self) -> Self {
        match self {
            Direction::North => Direction::West,
            Direction::East => Direction::North,
            Direction::South => Direction::East,
            Direction::West => Direction::South,
        }
    }

    fn turn_right(self) -> Self {
        match self {
            Direction::North => Direction::East,
            Direction::East => Direction::South,
            Direction::South => Direction::West,
            Direction::West => Direction::North,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
struct Position {
    row: usize,
    col: usize,
}

impl Position {
    fn step(self, direction: Direction) -> Option<Position> {
        let (dr, dc) = direction.step();
        let row = self.row.checked_add_signed(dr)?;
        let col = self.col.checked_add_signed(dc)?;
        Some(Position { row, col })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
struct Reindeer {
    position: Position,
    direction: Direction,
}

impl Reindeer {
    fn turned_left(self) -> Self {
        Reindeer {
            direction: self.direction.turn_left(),
            ..self
        }
    }
    fn turned_right(self) -> Self {
        Reindeer {
            direction: self.direction.turn_right(),
            ..self
        }
    }
    fn stepped(self) -> Option<Self> {
        Some(Reindeer {
            position: self.position.step(self.direction)?,
            ..self
        })
    }
}

struct SearchResult {
    lowest_score: u64,
    scores: HashMap<Reindeer, u64>,
    came_from: HashMap<Reindeer, Vec<Reindeer>>,
}

impl SearchResult {
    fn best_path_tiles(&self, end: Position) -> HashSet<Position> {
        let mut states_walked: HashSet<Reindeer> = HashSet::new();
        let mut positions: HashSet<Position> = HashSet::new();
        let mut worklist: Vec<Reindeer> = self
            .scores
            .iter()
            .filter(|&(&reindeer, &score)| score == self.lowest_score && reindeer.position == end)
            .map(|(&reindeer, _)| reindeer)
            .collect();

        while let Some(state) = worklist.pop() {
            if !states_walked.insert(state) {
                continue;
            }
            positions.insert(state.position);

            // start state is not in came from so we handle with .get()
            if let Some(previous) = self.came_from.get(&state) {
                worklist.extend(previous);
            }
        }
        positions
    }
}

struct Maze {
    obstacles: Vec<Vec<bool>>,
    start: Position,
    end: Position,
}

impl Maze {
    fn is_open(&self, position: Position) -> bool {
        matches!(
            self.obstacles
                .get(position.row)
                .and_then(|row| row.get(position.col)),
            Some(false)
        )
    }

    fn possible_moves(&self, reindeer: Reindeer) -> Vec<(u64, Reindeer)> {
        let mut moves = vec![
            (1000, reindeer.turned_left()),
            (1000, reindeer.turned_right()),
        ];
        if let Some(next) = reindeer.stepped()
            && self.is_open(next.position)
        {
            moves.push((1, next));
        }
        moves
    }

    fn search(&self) -> Option<SearchResult> {
        let mut best_score: Option<u64> = None;
        let mut best_scores: HashMap<Reindeer, u64> = HashMap::new();
        let mut came_from: HashMap<Reindeer, Vec<Reindeer>> = HashMap::new();
        let mut queue: BinaryHeap<Reverse<(u64, Reindeer, Option<Reindeer>)>> = BinaryHeap::new();
        let start = Reindeer {
            position: self.start,
            direction: Direction::East,
        };
        queue.push(Reverse((0, start, None)));

        while let Some(Reverse((score, reindeer, last_state))) = queue.pop() {
            if best_score.is_some_and(|b| score > b) {
                continue;
            }

            let current_best = best_scores.get(&reindeer);
            match current_best {
                None => {
                    if let Some(from) = last_state {
                        came_from.entry(reindeer).or_default().push(from);
                    }
                }
                Some(&n) if score > n => {
                    continue;
                }
                Some(&n) if score == n => {
                    if let Some(from) = last_state {
                        came_from.entry(reindeer).or_default().push(from);
                    }
                    continue;
                }
                _ => {
                    unreachable!("binary heap should prevent a lower score from appearing later")
                }
            }

            if reindeer.position == self.end && best_score.is_none() {
                best_score = Some(score);
            } else {
                let moves = self.possible_moves(reindeer);
                for (cost, next_state) in moves {
                    queue.push(Reverse((score + cost, next_state, Some(reindeer))));
                }
            }

            best_scores.insert(reindeer, score);
        }
        best_score.map(|n| SearchResult {
            lowest_score: n,
            scores: best_scores,
            came_from,
        })
    }
}

fn find_tile(input: &str, marker: char) -> Option<Position> {
    input.lines().enumerate().find_map(|(row, line)| {
        let col = line.find(marker)?;
        Some(Position { row, col })
    })
}

fn parse(input: &str) -> Maze {
    let obstacles: Vec<Vec<bool>> = input
        .lines()
        .map(|line| line.bytes().map(|byte| byte == b'#').collect())
        .collect();
    let Some(start) = find_tile(input, 'S') else {
        eprintln!("bad input: no start position (S) found in the input");
        std::process::exit(1);
    };
    let Some(end) = find_tile(input, 'E') else {
        eprintln!("bad input: no end position (E) found in the input");
        std::process::exit(1);
    };
    Maze {
        obstacles,
        start,
        end,
    }
}

fn part_1(input: &str) -> u64 {
    let maze = parse(input);
    let Some(result) = maze.search() else {
        eprintln!("could not reach the end (E) of the input");
        std::process::exit(1);
    };
    result.lowest_score
}

fn part_2(input: &str) -> usize {
    let maze = parse(input);
    let Some(result) = maze.search() else {
        eprintln!("could not reach the end (E) of the input");
        std::process::exit(1);
    };
    result.best_path_tiles(maze.end).len()
}
