use std::collections::HashSet;

fn main() {
    aoc::run(
        env!("CARGO_MANIFEST_DIR"),
        env!("CARGO_BIN_NAME"),
        part_1,
        part_2,
    );
}

fn parse(input: &str) -> (Vec<Vec<bool>>, (usize, usize)) {
    let grid: Vec<Vec<bool>> = input
        .lines()
        .map(|line| line.bytes().map(|byte| byte == b'#').collect())
        .collect();
    let Some(guard_pos) = input.lines().enumerate().find_map(|(r, line)| {
        let c = line.find('^')?;
        Some((r, c))
    }) else {
        eprintln!("cannot find guard");
        std::process::exit(1);
    };
    (grid, guard_pos)
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Direction {
    Left,
    Right,
    Up,
    Down,
}

impl Direction {
    fn step(self) -> (isize, isize) {
        match self {
            Direction::Left => (0, -1),
            Direction::Right => (0, 1),
            Direction::Up => (-1, 0),
            Direction::Down => (1, 0),
        }
    }
    fn turn(self) -> Direction {
        match self {
            Direction::Left => Direction::Up,
            Direction::Right => Direction::Down,
            Direction::Up => Direction::Right,
            Direction::Down => Direction::Left,
        }
    }
}

fn walk(
    grid: &[Vec<bool>],
    start: (usize, usize),
    extra: Option<(usize, usize)>,
) -> Option<HashSet<(usize, usize)>> {
    let (r, c) = start;
    let mut guard_pos = start;
    let mut direction = Direction::Up;

    let mut visited = HashSet::from([(r, c, direction)]);
    loop {
        let (r, c) = guard_pos;
        let (dr, dc) = direction.step();

        let Some(r) = r.checked_add_signed(dr) else {
            break;
        };
        let Some(c) = c.checked_add_signed(dc) else {
            break;
        };

        let Some(obstacle_row) = grid.get(r) else {
            break;
        };
        let Some(blocked) = obstacle_row.get(c) else {
            break;
        };
        if *blocked || Some((r, c)) == extra {
            direction = direction.turn();
            continue;
        }
        if !visited.insert((r, c, direction)) {
            return None;
        }
        guard_pos = (r, c);
    }
    Some(visited.iter().map(|&(r, c, _)| (r, c)).collect())
}

fn part_1(input: &str) -> usize {
    let (grid, start) = parse(input);
    let Some(visited) = walk(&grid, start, None) else {
        eprintln!("the guard's walk never ended!");
        std::process::exit(1);
    };
    visited.len()
}

fn part_2(input: &str) -> usize {
    let (grid, start) = parse(input);
    let Some(visited) = walk(&grid, start, None) else {
        eprintln!("the guard's walk never ended!");
        std::process::exit(1);
    };
    visited
        .iter()
        .filter(|(r, c)| (*r, *c) != start && walk(&grid, start, Some((*r, *c))).is_none())
        .count()
}
