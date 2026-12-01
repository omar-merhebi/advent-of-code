use std::collections::HashMap;

fn main() {
    aoc::run(
        env!("CARGO_MANIFEST_DIR"),
        env!("CARGO_BIN_NAME"),
        part_1,
        part_2,
    );
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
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

    fn gps(self) -> u64 {
        let row = u64::try_from(self.row).expect("usize row should convert to u64") * 100;
        let col = u64::try_from(self.col).expect("usize col should convert to u64");
        row + col
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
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
}

impl TryFrom<u8> for Direction {
    type Error = String;

    fn try_from(character: u8) -> Result<Self, Self::Error> {
        match character {
            b'^' => Ok(Direction::North),
            b'>' => Ok(Direction::East),
            b'v' => Ok(Direction::South),
            b'<' => Ok(Direction::West),
            _ => Err(format!(
                "unrecognized direction character: {}",
                char::from(character)
            )),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Tile {
    Empty,
    Box,
    Wall,
    BoxLeft,
    BoxRight,
}

impl TryFrom<u8> for Tile {
    type Error = String;

    fn try_from(character: u8) -> Result<Self, Self::Error> {
        match character {
            b'O' => Ok(Tile::Box),
            b'#' => Ok(Tile::Wall),
            // robot sits on an empty tile and its position is tracked separately
            b'.' | b'@' => Ok(Tile::Empty),
            _ => Err(format!(
                "unrecognized tile character: {}",
                char::from(character)
            )),
        }
    }
}

struct Warehouse {
    map: Vec<Vec<Tile>>,
    robot: Position,
}

impl Warehouse {
    fn widen(&self) -> Warehouse {
        let map: Vec<Vec<Tile>> = self
            .map
            .iter()
            .map(|row| {
                row.iter()
                    .flat_map(|&tile| match tile {
                        Tile::Empty => [Tile::Empty, Tile::Empty],
                        Tile::Wall => [Tile::Wall, Tile::Wall],
                        Tile::Box => [Tile::BoxLeft, Tile::BoxRight],
                        _ => unreachable!("map was already widened (contains half boxes)"),
                    })
                    .collect()
            })
            .collect();

        let robot = Position {
            row: self.robot.row,
            col: self.robot.col * 2,
        };

        Warehouse { map, robot }
    }
    fn tile_at(&self, position: Position) -> Option<Tile> {
        Some(*self.map.get(position.row)?.get(position.col)?)
    }

    fn boxes_to_push(
        &self,
        direction: Direction,
        current_pos: Position,
    ) -> Option<HashMap<Position, Tile>> {
        let next = current_pos.step(direction)?;
        let mut worklist: Vec<Position> = vec![next];
        let mut to_push: HashMap<Position, Tile> = HashMap::new();

        while let Some(pos) = worklist.pop() {
            if to_push.contains_key(&pos) {
                continue;
            }
            let tile = self.tile_at(pos)?;
            let (left, right) = match tile {
                Tile::Empty => {
                    continue;
                }
                Tile::Wall => {
                    return None;
                }
                Tile::Box => {
                    to_push.insert(pos, tile);
                    let next_pos = pos.step(direction)?;
                    worklist.push(next_pos);
                    continue;
                }
                Tile::BoxLeft => (pos, pos.step(Direction::East)?),
                Tile::BoxRight => (pos.step(Direction::West)?, pos),
            };
            let next_left = left.step(direction)?;
            let next_right = right.step(direction)?;
            to_push.insert(left, Tile::BoxLeft);
            to_push.insert(right, Tile::BoxRight);
            worklist.push(next_right);
            worklist.push(next_left);
        }
        Some(to_push)
    }

    fn move_robot(&mut self, direction: Direction) {
        let current_position = self.robot;
        let Some(to_push) = self.boxes_to_push(direction, current_position) else {
            return;
        };
        self.robot = self
            .robot
            .step(direction)
            .expect("if to_push is not None, the robot should be able to move");

        // overwrite all the positions as empty first
        for &pos in to_push.keys() {
            self.map[pos.row][pos.col] = Tile::Empty;
        }
        for (pos, tile) in to_push {
            let next = pos.step(direction).expect(
                "the next position should already be validated as in range by boxes_to_push",
            );
            self.map[next.row][next.col] = tile;
        }
    }
}

fn parse_raw(input: &str) -> Result<(Warehouse, Vec<Direction>), String> {
    let (input_map, input_moves) = input
        .split_once("\n\n")
        .ok_or("The input should have a blank line separating the two halves of its input")?;

    let map: Vec<Vec<Tile>> = input_map
        .lines()
        .map(|line| line.bytes().map(Tile::try_from).collect())
        .collect::<Result<_, _>>()?;

    let robot: Position = input_map
        .lines()
        .enumerate()
        .find_map(|(row, line)| {
            line.bytes().enumerate().find_map(|(col, tile)| match tile {
                b'@' => Some(Position { row, col }),
                _ => None,
            })
        })
        .ok_or("no robot (@) found in the map".to_string())?;

    let warehouse = Warehouse { map, robot };

    let moves: Vec<Direction> = input_moves
        .bytes()
        .filter(|&ch| !ch.is_ascii_whitespace())
        .map(Direction::try_from)
        .collect::<Result<_, _>>()?;

    Ok((warehouse, moves))
}

fn parse(input: &str) -> (Warehouse, Vec<Direction>) {
    // moves
    //     .iter()
    //     .for_each(|&direction| warehouse.move_robot(direction));
    match parse_raw(input) {
        Ok(result) => result,
        Err(e) => {
            eprintln!("Unable to parse input: {e}");
            std::process::exit(1);
        }
    }
}

fn execute_moves(warehouse: &mut Warehouse, moves: &[Direction]) {
    for &direction in moves {
        warehouse.move_robot(direction);
    }
}

fn gps_sum(warehouse: &Warehouse) -> u64 {
    warehouse
        .map
        .iter()
        .enumerate()
        .flat_map(|(r, row)| {
            row.iter()
                .enumerate()
                .map(move |(c, tile)| (r, c, tile))
                .filter(|(_, _, tile)| matches!(**tile, Tile::Box | Tile::BoxLeft))
        })
        .map(|(row, col, _)| Position { row, col }.gps())
        .sum()
}

fn part_1(input: &str) -> u64 {
    let (mut warehouse, moves) = parse(input);
    execute_moves(&mut warehouse, &moves);
    gps_sum(&warehouse)
}

fn part_2(input: &str) -> u64 {
    let (warehouse, moves) = parse(input);
    let mut warehouse = warehouse.widen();
    execute_moves(&mut warehouse, &moves);
    gps_sum(&warehouse)
}
