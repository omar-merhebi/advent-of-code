use regex::Regex;
use std::cmp::Ordering;

fn main() {
    aoc::run(
        env!("CARGO_MANIFEST_DIR"),
        env!("CARGO_BIN_NAME"),
        part_1,
        part_2,
    );
}

// functions rather than consts: the example's space is smaller, and which
// input is running is only known once the program starts
fn width() -> isize {
    if aoc::is_example() { 11 } else { 101 }
}

fn height() -> isize {
    if aoc::is_example() { 7 } else { 103 }
}

fn mid_x() -> isize {
    (width() - 1) / 2
}

fn mid_y() -> isize {
    (height() - 1) / 2
}

fn period() -> isize {
    width() * height()
}

const STEPS: [(isize, isize); 8] = [
    // (x, y)
    (0, -1),
    (0, 1),
    (1, -1),
    (1, 0),
    (1, 1),
    (-1, -1),
    (-1, 0),
    (-1, 1),
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Position {
    x: isize,
    y: isize,
}

impl Position {
    fn parse(x: &str, y: &str) -> Self {
        Position {
            x: x.parse()
                .expect("coord with a max of 3 digits parses into isize"),
            y: y.parse()
                .expect("coord with a max of 3 digits parses into isize"),
        }
    }
    fn quadrant(self) -> Option<usize> {
        let x_ord = self.x.cmp(&mid_x());
        let y_ord = self.y.cmp(&mid_y());
        match (x_ord, y_ord) {
            (Ordering::Equal, _) | (_, Ordering::Equal) => None,
            (Ordering::Less, Ordering::Less) => Some(0),
            (Ordering::Greater, Ordering::Less) => Some(1),
            (Ordering::Less, Ordering::Greater) => Some(2),
            (Ordering::Greater, Ordering::Greater) => Some(3),
        }
    }
    fn as_idx(self) -> Option<(usize, usize)> {
        let x = usize::try_from(self.x).ok()?;
        let y = usize::try_from(self.y).ok()?;
        Some((x, y))
    }
    fn step(self, step: (isize, isize)) -> Option<(usize, usize)> {
        let (dx, dy) = step;
        let new_coords = Position {
            x: self.x + dx,
            y: self.y + dy,
        };
        new_coords.as_idx()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Robot {
    position: Position,
    velocity: Position,
}

impl Robot {
    fn patrol(self, seconds: isize) -> Position {
        let delta_x = self.velocity.x * seconds;
        let delta_y = self.velocity.y * seconds;
        let x = (self.position.x + delta_x).rem_euclid(width());
        let y = (self.position.y + delta_y).rem_euclid(height());
        Position { x, y }
    }
}

fn new_positions(robots: &[Robot], seconds: isize) -> Vec<Position> {
    robots.iter().map(|robot| robot.patrol(seconds)).collect()
}

fn safety_factor(robots: &[Robot], seconds: isize) -> u64 {
    let robots_final = new_positions(robots, seconds);
    let mut counts = [0_u64; 4];
    for position in robots_final {
        let Some(i) = position.quadrant() else {
            continue;
        };
        counts[i] += 1;
    }
    counts.iter().product()
}

fn robot_at(map: &[Vec<bool>], position: Position, step: (isize, isize)) -> bool {
    position
        .step(step)
        .and_then(|(x, y)| map.get(y).and_then(|row| row.get(x)))
        .copied()
        .unwrap_or(false)
}
fn neighbors_for(position: Position, grid: &[Vec<bool>]) -> usize {
    STEPS
        .iter()
        .filter(|&&step| robot_at(grid, position, step))
        .count()
}

fn occupied(positions: &[Position]) -> Vec<Vec<bool>> {
    let width = usize::try_from(width()).expect("width converts to usize");
    let height = usize::try_from(height()).expect("height converts to usize");
    let mut grid = vec![vec![false; width]; height];
    for position in positions {
        let (x, y) = position
            .as_idx()
            .expect("guaranteed to be a position in the grid because it is computed from it");
        grid[y][x] = true;
    }
    grid
}

fn count_neighbors(positions: &[Position]) -> usize {
    let grid = occupied(positions);
    positions.iter().map(|&pos| neighbors_for(pos, &grid)).sum()
}

fn find_easter_egg(robots: &[Robot]) -> usize {
    // logic: when the robots form a shape, it will be at the point where
    // the number of neighboring robots is at its maximum. Also, the
    // pattern of robots repeats at most every period() so that is the maximum
    // number of seconds to search until.
    usize::try_from(
        (0..period())
            .max_by_key(|&seconds| {
                let positions = new_positions(robots, seconds);
                count_neighbors(&positions)
            })
            .expect("0..period() is never empty"),
    )
    .expect("a second between 0 and width() * height() always fits in a usize")
}
fn parse(input: &str) -> Vec<Robot> {
    let re = Regex::new(r"p=(-?[0-9]{1,3}),(-?[0-9]{1,3}) v=(-?[0-9]{1,3}),(-?[0-9]{1,3})")
        .expect("pattern is valid");
    re.captures_iter(input)
        .map(|caps| {
            let (_, [p_x, p_y, v_x, v_y]) = caps.extract();
            let position = Position::parse(p_x, p_y);
            let velocity = Position::parse(v_x, v_y);
            Robot { position, velocity }
        })
        .collect()
}

#[allow(dead_code)]
fn render(robots: &[Robot], seconds: usize) -> String {
    let seconds =
        isize::try_from(seconds).expect("seconds were a an isize first so they convert back fine");
    let positions = new_positions(robots, seconds);
    let grid = occupied(&positions);
    grid.iter()
        .map(|row| {
            row.iter()
                .map(|tile| match tile {
                    true => '#',
                    false => ' ',
                })
                .collect::<String>()
        })
        .collect::<Vec<String>>()
        .join("\n")
}

fn part_1(input: &str) -> u64 {
    let robots = parse(input);
    safety_factor(&robots, 100)
}

fn part_2(input: &str) -> usize {
    let robots = parse(input);
    let easter_egg = find_easter_egg(&robots);
    // eprintln!("{}", render(&robots, easter_egg));
    easter_egg
}
