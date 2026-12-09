use aoc::grid::{Dir4, Grid, Position};
use std::ops::{BitAnd, BitAndAssign, Not};

fn main() {
    aoc::run(
        env!("CARGO_MANIFEST_DIR"),
        env!("CARGO_BIN_NAME"),
        part_1,
        part_2,
    );
}

#[derive(Clone, Copy, Eq, PartialEq)]
struct Candidates(u8);

impl Candidates {
    // bit:     6 5 4 3 2 1 0
    // tile:    # J L 7 F - |
    // north:   0 1 1 0 0 0 1
    // south:   0 0 0 1 1 0 1
    // east:    0 0 1 0 1 1 0
    // west:    0 1 0 1 0 1 0

    const EMPTY: Self = Self(0);

    const OBSTRUCTION: Self = Self(1 << 6); // #
    const NORTH_WEST: Self = Self(1 << 5); // J
    const NORTH_EAST: Self = Self(1 << 4); // L
    const SOUTH_WEST: Self = Self(1 << 3); // 7
    const SOUTH_EAST: Self = Self(1 << 2); // F
    const HORIZONTAL: Self = Self(1 << 1); // -
    const VERTICAL: Self = Self(1 << 0); // |

    const SHAPES: [Self; 6] = [
        Self::NORTH_WEST,
        Self::NORTH_EAST,
        Self::SOUTH_WEST,
        Self::SOUTH_EAST,
        Self::HORIZONTAL,
        Self::VERTICAL,
    ];

    const CONNECTS_NORTH: Self = Self(Self::NORTH_WEST.0 | Self::NORTH_EAST.0 | Self::VERTICAL.0);
    const CONNECTS_SOUTH: Self = Self(Self::SOUTH_WEST.0 | Self::SOUTH_EAST.0 | Self::VERTICAL.0);
    const CONNECTS_EAST: Self = Self(Self::NORTH_EAST.0 | Self::SOUTH_EAST.0 | Self::HORIZONTAL.0);
    const CONNECTS_WEST: Self = Self(Self::NORTH_WEST.0 | Self::SOUTH_WEST.0 | Self::HORIZONTAL.0);
    const DAMAGED: Self = Self(
        Self::CONNECTS_NORTH.0
            | Self::CONNECTS_SOUTH.0
            | Self::CONNECTS_EAST.0
            | Self::CONNECTS_WEST.0,
    );
}

impl Candidates {
    fn parse(byte: u8) -> Self {
        match byte {
            b'#' => Self::OBSTRUCTION,
            b'.' => Self::DAMAGED,
            b'|' => Self::VERTICAL,
            b'-' => Self::HORIZONTAL,
            b'F' => Self::SOUTH_EAST,
            b'7' => Self::SOUTH_WEST,
            b'L' => Self::NORTH_EAST,
            b'J' => Self::NORTH_WEST,
            _ => {
                panic!(
                    "The input must only contain the following characters: '#', '.', '|', '-', 'F', '7', 'L', 'J'."
                );
            }
        }
    }

    fn connecting(dir: Dir4) -> Self {
        match dir {
            Dir4::North => Self::CONNECTS_NORTH,
            Dir4::East => Self::CONNECTS_EAST,
            Dir4::South => Self::CONNECTS_SOUTH,
            Dir4::West => Self::CONNECTS_WEST,
        }
    }

    fn can_connect(self, dir: Dir4) -> bool {
        let dir_connects = Self::connecting(dir);
        (self & dir_connects) != Self::EMPTY
    }

    fn must_connect(self, dir: Dir4) -> bool {
        let dir_connects = Self::connecting(dir);

        // if the candidate can only connect in this direction, it only has
        // connectors that can connect there
        (self & dir_connects) == self
    }

    fn is_resolved(self) -> bool {
        self.0.count_ones() == 1
    }

    fn base_print_time(self) -> u64 {
        match self {
            Self::VERTICAL => 2,
            Self::HORIZONTAL => 3,
            Self::SOUTH_EAST => 5,
            Self::SOUTH_WEST => 7,
            Self::NORTH_EAST => 11,
            Self::NORTH_WEST => 13,
            _ => 0,
        }
    }

    fn shapes(self) -> impl Iterator<Item = Self> {
        Self::SHAPES
            .into_iter()
            .filter(move |&shape| (shape & self) != Self::EMPTY)
    }
}

impl BitAnd for Candidates {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self {
        Self(self.0 & rhs.0)
    }
}

impl BitAndAssign for Candidates {
    fn bitand_assign(&mut self, rhs: Self) {
        self.0 &= rhs.0;
    }
}

impl Not for Candidates {
    type Output = Self;

    fn not(self) -> Self {
        // intersection with DAMAGED lets us only flip the used non-sentinel bits
        // i.e., does not flip bits 6 and 7.
        Self(!self.0 & Self::DAMAGED.0)
    }
}

fn parse(input: &str) -> Mainboard {
    let grid = Grid::parse(input, Candidates::parse);
    let trace_count = grid
        .iter()
        .filter(|&(_, &candidates)| candidates != Candidates::OBSTRUCTION)
        .count();

    Mainboard { grid, trace_count }
}

#[derive(Debug)]
struct Contradiction;

struct Mainboard {
    grid: Grid<Candidates>,
    trace_count: usize,
}

impl Mainboard {
    fn undo(&mut self, trail: &mut Vec<(Position, Candidates)>) {
        let grid = &mut self.grid;
        while let Some((pos, candidates)) = trail.pop() {
            let cell = grid
                .get_mut(pos)
                .expect("all positions in the trail should be on the grid");
            *cell = candidates;
        }
    }

    fn total_print_time(&self) -> u64 {
        self.grid
            .iter()
            .map(|(pos, &cell)| position_factor(pos) * cell.base_print_time())
            .sum()
    }

    fn trace_loop(&self, start: Position) -> Result<(), Contradiction> {
        let start_mask = self
            .grid
            .get(start)
            .expect("the start position should not be off grid");
        let mut direction = Dir4::ALL
            .into_iter()
            .find(|&dir| start_mask.can_connect(dir))
            .expect("the start tile should always connect in two directions");
        let mut position = start;

        let mut tile_count = 0;

        // each tile has two connections so for a loop to form, the first tile revisted
        // must be start.
        loop {
            tile_count += 1;
            let (next, &next_mask) = self
                .grid
                .get_relative(position, direction)
                .expect("a resolved tile should never connect off the grid");
            position = next;

            if position == start {
                return if self.trace_count == tile_count {
                    Ok(())
                } else {
                    Err(Contradiction)
                };
            }

            if !next_mask.is_resolved() {
                return Ok(());
            }

            direction = Dir4::ALL
                .into_iter()
                .find(|&dir| next_mask.can_connect(dir) && dir != direction.opposite())
                .expect("a resolved tile should connect in a second direction");
        }
    }

    fn solve(&mut self) -> Result<(), Contradiction> {
        let Some((position, &mask)) = self
            .grid
            .iter()
            .filter(|&(_, &mask)| !mask.is_resolved())
            .min_by_key(|&(_, &mask)| mask.0.count_ones())
        else {
            return Ok(());
        };

        for shape in mask.shapes() {
            let mut trail: Vec<(Position, Candidates)> = vec![(position, mask)];
            let cell = self
                .grid
                .get_mut(position)
                .expect("solve should only guess on-grid positions");
            *cell = shape;

            let mut worklist: Vec<Position> = unresolved_neighbors(&self.grid, position).collect();

            if self.deduce(&mut trail, &mut worklist).is_err() {
                self.undo(&mut trail);
                continue;
            }
            let invalid_trace = trail
                .iter()
                .filter(|&&(pos, _)| {
                    self.grid
                        .get(pos)
                        .expect("deduce should only have on-grid positions in its trail")
                        .is_resolved()
                })
                .any(|&(pos, _)| self.trace_loop(pos).is_err());

            if invalid_trace {
                self.undo(&mut trail);
                continue;
            }

            if self.solve().is_ok() {
                return Ok(());
            } else {
                self.undo(&mut trail);
            }
        }
        Err(Contradiction)
    }

    fn deduce(
        &mut self,
        trail: &mut Vec<(Position, Candidates)>,
        worklist: &mut Vec<Position>,
    ) -> Result<(), Contradiction> {
        let grid = &mut self.grid;
        while let Some(position) = worklist.pop() {
            let mut narrowed = grid
                .get(position)
                .copied()
                .expect("all positions in the worklist should be on the grid");
            for dir_to_neighbor in Dir4::ALL {
                let neighbor = grid
                    .get_relative(position, dir_to_neighbor)
                    .map(|(_, &candidates)| candidates)
                    .unwrap_or(Candidates::OBSTRUCTION);

                let dir_from_neighbor = dir_to_neighbor.opposite();

                if neighbor.must_connect(dir_from_neighbor) {
                    narrowed &= Candidates::connecting(dir_to_neighbor);
                }

                if !neighbor.can_connect(dir_from_neighbor) {
                    narrowed &= !(Candidates::connecting(dir_to_neighbor));
                }
            }

            if narrowed == Candidates::EMPTY {
                return Err(Contradiction);
            }

            let cell = grid
                .get_mut(position)
                .expect("all positions in the worklist should be on the grid");
            if narrowed != *cell {
                trail.push((position, *cell));
                *cell = narrowed;
                worklist.extend(unresolved_neighbors(grid, position));
            }
        }
        Ok(())
    }

    fn deduce_forced(&mut self) {
        let mut worklist: Vec<Position> = self
            .grid
            .iter()
            .filter_map(|(pos, &candidates)| (!candidates.is_resolved()).then_some(pos))
            .collect();
        self.deduce(&mut Vec::new(), &mut worklist)
            .expect("forced deduction should never leave a cell with no candidate shapes");
    }
}

fn unresolved_neighbors(
    grid: &Grid<Candidates>,
    position: Position,
) -> impl Iterator<Item = Position> {
    grid.neighbors4(position)
        .filter_map(|(pos, &mask)| (!mask.is_resolved()).then_some(pos))
}

fn position_factor(position: Position) -> u64 {
    let row = u64::try_from(position.row).expect("row index should fit in u64");
    let col = u64::try_from(position.col).expect("column index should fit in u64");

    1 + row + 1000 * col
}

fn part_1(input: &str) -> u64 {
    let mut board = parse(input);
    board.deduce_forced();
    board.total_print_time()
}

fn part_2(input: &str) -> u64 {
    let mut board = parse(input);
    board.deduce_forced();
    board.solve().expect("part 2 should have a solution");
    board.total_print_time()
}
