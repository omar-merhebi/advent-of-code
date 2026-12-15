use std::fmt;
use std::ops::{Add, Div, Index, IndexMut, Mul, Neg, Sub};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Ord, PartialOrd)]
pub struct Position {
    pub row: usize,
    pub col: usize,
}

impl Position {
    pub fn step(self, offset: impl Into<Offset>) -> Option<Self> {
        let offset = offset.into();
        let row = self.row.checked_add_signed(offset.row)?;
        let col = self.col.checked_add_signed(offset.col)?;
        Some(Self { row, col })
    }

    pub fn offset_to(self, target: Position) -> Offset {
        let row = to_signed(self.row);
        let col = to_signed(self.col);
        let target_row = to_signed(target.row);
        let target_col = to_signed(target.col);

        Offset {
            row: target_row - row,
            col: target_col - col,
        }
    }
}

fn to_signed(num: usize) -> isize {
    isize::try_from(num).expect("the grid vec cannot exceed isize::MAX bytes")
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Offset {
    pub row: isize,
    pub col: isize,
}

impl Offset {
    pub fn flip_horizontal(self) -> Self {
        // mirror left/right
        Self {
            row: self.row,
            col: -self.col,
        }
    }

    pub fn flip_vertical(self) -> Self {
        // flip upside down
        Self {
            row: -self.row,
            col: self.col,
        }
    }

    pub fn rotate_right(self) -> Self {
        Self {
            row: self.col,
            col: -self.row,
        }
    }

    pub fn rotate_left(self) -> Self {
        Self {
            row: -self.col,
            col: self.row,
        }
    }

    fn repeat_rotation(self, rotate: impl Fn(Self) -> Self, times: usize) -> Self {
        let net_turns = times % 4;
        (0..net_turns).fold(self, |offset, _| rotate(offset))
    }

    pub fn rotate_right_by(self, times: usize) -> Self {
        self.repeat_rotation(Self::rotate_right, times)
    }

    pub fn rotate_left_by(self, times: usize) -> Self {
        self.repeat_rotation(Self::rotate_left, times)
    }

    pub fn manhattan_length(self) -> usize {
        let row_disp = self.row.unsigned_abs();
        let col_disp = self.col.unsigned_abs();
        row_disp + col_disp
    }

    pub fn l1_ball(radius: usize) -> impl Iterator<Item = Self> {
        let radius = isize::try_from(radius).expect("radius should fit in isize");
        (-radius..=radius).flat_map(move |row| {
            let colmax = radius - row.abs();
            (-colmax..=colmax).map(move |col| Self { row, col })
        })
    }
}

impl From<Position> for Offset {
    fn from(p: Position) -> Self {
        Self {
            row: to_signed(p.row),
            col: to_signed(p.col),
        }
    }
}

impl From<Dir4> for Offset {
    fn from(value: Dir4) -> Self {
        value.offset()
    }
}

impl From<Dir8> for Offset {
    fn from(value: Dir8) -> Self {
        value.offset()
    }
}

impl Add for Offset {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self {
            row: self.row + other.row,
            col: self.col + other.col,
        }
    }
}

impl Sub for Offset {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self {
            row: self.row - other.row,
            col: self.col - other.col,
        }
    }
}

impl Div<isize> for Offset {
    type Output = Self;

    fn div(self, rhs: isize) -> Self {
        Self {
            row: self.row / rhs,
            col: self.col / rhs,
        }
    }
}

impl Mul<isize> for Offset {
    type Output = Self;

    fn mul(self, rhs: isize) -> Self {
        Self {
            row: self.row * rhs,
            col: self.col * rhs,
        }
    }
}

impl Neg for Offset {
    type Output = Self;

    fn neg(self) -> Self {
        Self {
            row: -self.row,
            col: -self.col,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Ord, PartialOrd)]
pub enum Dir4 {
    North,
    East,
    South,
    West,
}

impl Dir4 {
    pub const ALL: [Dir4; 4] = [Self::North, Self::East, Self::South, Self::West];

    pub fn offset(self) -> Offset {
        match self {
            Self::North => Offset { row: -1, col: 0 },
            Self::East => Offset { row: 0, col: 1 },
            Self::South => Offset { row: 1, col: 0 },
            Self::West => Offset { row: 0, col: -1 },
        }
    }

    pub fn turn_right(self) -> Self {
        match self {
            Self::North => Self::East,
            Self::East => Self::South,
            Self::South => Self::West,
            Self::West => Self::North,
        }
    }

    pub fn turn_left(self) -> Self {
        match self {
            Self::North => Self::West,
            Self::East => Self::North,
            Self::South => Self::East,
            Self::West => Self::South,
        }
    }

    pub fn opposite(self) -> Self {
        match self {
            Self::North => Self::South,
            Self::East => Self::West,
            Self::South => Self::North,
            Self::West => Self::East,
        }
    }

    fn repeat_turn(self, turn: impl Fn(Self) -> Self, times: usize) -> Self {
        let net_turns = times % Self::ALL.len();
        (0..net_turns).fold(self, |direction, _| turn(direction))
    }

    pub fn turn_right_by(self, times: usize) -> Self {
        self.repeat_turn(Self::turn_right, times)
    }

    pub fn turn_left_by(self, times: usize) -> Self {
        self.repeat_turn(Self::turn_left, times)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Ord, PartialOrd)]
pub enum Dir8 {
    North,
    NorthEast,
    East,
    SouthEast,
    South,
    SouthWest,
    West,
    NorthWest,
}

impl Dir8 {
    pub const ALL: [Dir8; 8] = [
        Self::North,
        Self::NorthEast,
        Self::East,
        Self::SouthEast,
        Self::South,
        Self::SouthWest,
        Self::West,
        Self::NorthWest,
    ];

    pub fn offset(self) -> Offset {
        match self {
            Self::North => Offset { row: -1, col: 0 },
            Self::NorthEast => Offset { row: -1, col: 1 },
            Self::East => Offset { row: 0, col: 1 },
            Self::SouthEast => Offset { row: 1, col: 1 },
            Self::South => Offset { row: 1, col: 0 },
            Self::SouthWest => Offset { row: 1, col: -1 },
            Self::West => Offset { row: 0, col: -1 },
            Self::NorthWest => Offset { row: -1, col: -1 },
        }
    }

    pub fn turn_right(self) -> Self {
        match self {
            Self::North => Self::NorthEast,
            Self::NorthEast => Self::East,
            Self::East => Self::SouthEast,
            Self::SouthEast => Self::South,
            Self::South => Self::SouthWest,
            Self::SouthWest => Self::West,
            Self::West => Self::NorthWest,
            Self::NorthWest => Self::North,
        }
    }

    pub fn turn_left(self) -> Self {
        match self {
            Self::North => Self::NorthWest,
            Self::NorthEast => Self::North,
            Self::East => Self::NorthEast,
            Self::SouthEast => Self::East,
            Self::South => Self::SouthEast,
            Self::SouthWest => Self::South,
            Self::West => Self::SouthWest,
            Self::NorthWest => Self::West,
        }
    }

    pub fn opposite(self) -> Self {
        match self {
            Self::North => Self::South,
            Self::NorthEast => Self::SouthWest,
            Self::East => Self::West,
            Self::SouthEast => Self::NorthWest,
            Self::South => Self::North,
            Self::SouthWest => Self::NorthEast,
            Self::West => Self::East,
            Self::NorthWest => Self::SouthEast,
        }
    }

    fn repeat_turn(self, turn: impl Fn(Self) -> Self, times: usize) -> Self {
        let net_turns = times % Self::ALL.len();
        (0..net_turns).fold(self, |direction, _| turn(direction))
    }

    pub fn turn_right_by(self, times: usize) -> Self {
        self.repeat_turn(Self::turn_right, times)
    }

    pub fn turn_left_by(self, times: usize) -> Self {
        self.repeat_turn(Self::turn_left, times)
    }

    pub fn is_diagonal(self) -> bool {
        !matches!(self, Self::North | Self::East | Self::South | Self::West)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grid<T> {
    cells: Vec<T>,
    width: usize,
    height: usize,
}

impl<T> Grid<T> {
    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn parse(input: &str, parse_cell: impl Fn(u8) -> T) -> Self {
        let height = input.lines().count();
        let width = input.lines().next().map_or(0, str::len);
        let all_same_len = input.lines().all(|line| line.len() == width);
        assert!(
            all_same_len,
            "All lines of the input grid must be as long as the first line (first line width is {width})"
        );
        assert!(width != 0, "The input must have nonzero width");

        let cells = input.lines().flat_map(str::bytes).map(parse_cell).collect();
        Self {
            cells,
            width,
            height,
        }
    }

    pub fn full_like<U>(&self, fill_value: U) -> Grid<U>
    where
        U: Clone,
    {
        Grid {
            cells: vec![fill_value; self.height * self.width],
            height: self.height,
            width: self.width,
        }
    }

    pub fn get(&self, position: Position) -> Option<&T> {
        let idx = self.index_of(position)?;
        self.cells.get(idx)
    }

    pub fn get_mut(&mut self, position: Position) -> Option<&mut T> {
        let idx = self.index_of(position)?;
        self.cells.get_mut(idx)
    }

    pub fn index_of(&self, position: Position) -> Option<usize> {
        if position.col >= self.width || position.row >= self.height {
            return None;
        }
        Some(position.row * self.width + position.col)
    }

    pub fn position_of(&self, index: usize) -> Option<Position> {
        let row = index / self.width;
        let col = index % self.width;
        if row >= self.height {
            return None;
        }
        Some(Position { row, col })
    }

    pub fn iter(&self) -> impl Iterator<Item = (Position, &T)> {
        self.cells.iter().enumerate().map(|(index, cell)| {
            (
                self.position_of(index)
                    .expect("Grid::iter should only iterate over on-grid positions"),
                cell,
            )
        })
    }

    pub fn map<U>(&self, f: impl Fn(&T) -> U) -> Grid<U> {
        let cells = self.cells.iter().map(f).collect();
        let width = self.width;
        let height = self.height;
        Grid {
            cells,
            width,
            height,
        }
    }

    pub fn step(&self, position: Position, offset: impl Into<Offset>) -> Option<Position> {
        let new_position = position.step(offset.into())?;
        self.index_of(new_position)?;
        Some(new_position)
    }

    pub fn neighbors4(&self, position: Position) -> impl Iterator<Item = (Position, &T)> {
        Dir4::ALL
            .into_iter()
            .filter_map(move |dir| self.get_relative(position, dir))
    }

    pub fn neighbors8(&self, position: Position) -> impl Iterator<Item = (Position, &T)> {
        Dir8::ALL
            .into_iter()
            .filter_map(move |dir| self.get_relative(position, dir))
    }

    pub fn get_relative(
        &self,
        position: Position,
        offset: impl Into<Offset>,
    ) -> Option<(Position, &T)> {
        let new_position = position.step(offset.into())?;
        let val = self.get(new_position)?;
        Some((new_position, val))
    }

    pub fn row(&self, r: usize) -> &[T] {
        assert!(
            r < self.height,
            "row index out of bounds: the grid has {} row index {} was given",
            self.height,
            r
        );
        let start = r * self.width;
        &self.cells[start..start + self.width]
    }
}

impl Grid<bool> {
    pub fn parse_bool(input: &str, true_bytes: &[u8], false_bytes: &[u8]) -> Self {
        if let Some(&byte) = true_bytes.iter().find(|byte| false_bytes.contains(byte)) {
            panic!(
                "cannot parse the same byte as both true and false; found '{}' in true_bytes and false_bytes",
                byte as char
            )
        }
        let parser = |byte: u8| {
            if true_bytes.contains(&byte) {
                true
            } else if false_bytes.contains(&byte) {
                false
            } else {
                panic!(
                    "unexpected input byte '{}'; this byte is not in true_bytes or false_bytes",
                    byte as char
                )
            }
        };
        Self::parse(input, parser)
    }

    pub fn is_true(&self, position: Position) -> bool {
        self.get(position) == Some(&true)
    }
}

impl<T: fmt::Display> fmt::Display for Grid<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let padding = f.width().unwrap_or_else(|| {
            let widest = self
                .cells
                .iter()
                .map(|cell| cell.to_string().len())
                .max()
                .unwrap_or(0);
            if widest <= 1 { 1 } else { widest + 1 }
        });
        for line in self.cells.chunks(self.width) {
            for cell in line {
                write!(f, "{:>padding$}", cell)?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

impl<T> Index<Position> for Grid<T> {
    type Output = T;
    fn index(&self, position: Position) -> &Self::Output {
        let Some(value) = self.get(position) else {
            panic!(
                "position out of bounds: the grid has shape (H={}, W={}) but the position is {position:?}",
                self.height, self.width
            );
        };
        value
    }
}

impl<T> Index<usize> for Grid<T> {
    type Output = T;
    fn index(&self, index: usize) -> &Self::Output {
        &self.cells[index]
    }
}

impl<T> IndexMut<Position> for Grid<T> {
    fn index_mut(&mut self, position: Position) -> &mut Self::Output {
        let width = self.width;
        let height = self.height;
        let Some(value) = self.get_mut(position) else {
            panic!(
                "position out of bounds: the grid has shape (H={height}, W={width}) but the position is {position:?}"
            );
        };
        value
    }
}

impl<T> IndexMut<usize> for Grid<T> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.cells[index]
    }
}

/// Return the first position that a byte occurs in a grid input.
pub fn find_byte(input: &str, byte: u8) -> Option<Position> {
    find_bytes(input, byte).next()
}

/// Return an iterator of all positions that a byte occurs in a grid input.
pub fn find_bytes(input: &str, byte: u8) -> impl Iterator<Item = Position> {
    input.lines().enumerate().flat_map(move |(row, line)| {
        line.bytes()
            .enumerate()
            .filter_map(move |(col, cell)| (cell == byte).then_some(Position { row, col }))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use itertools::Itertools;
    use std::{collections::HashSet, convert::identity};

    const SMALL_GRID: &str = "abc\ndef";
    const RAGGED: &str = "abc\nde";
    const REPEATED_BYTES: &str = "abc\ndef\naab\nbcc";

    #[test]
    fn get_returns_cell_at_position() {
        let first_cell_pos = Position { row: 0, col: 0 };
        let first_cell_second_row_pos = Position { row: 1, col: 0 };
        let last_cell_pos = Position { row: 1, col: 2 };

        let grid = Grid::parse(SMALL_GRID, identity);

        let first_cell = grid.get(first_cell_pos);
        let first_cell_second_row = grid.get(first_cell_second_row_pos);
        let last_cell = grid.get(last_cell_pos);
        assert_eq!(first_cell, Some(&b'a'));
        assert_eq!(first_cell_second_row, Some(&b'd'));
        assert_eq!(last_cell, Some(&b'f'));
    }

    #[test]
    fn get_returns_none_off_grid() {
        let col_too_large_pos = Position { row: 0, col: 3 };
        let row_too_large_pos = Position { row: 2, col: 0 };

        let grid = Grid::parse(SMALL_GRID, identity);

        let col_too_large = grid.get(col_too_large_pos);
        let row_too_large = grid.get(row_too_large_pos);
        assert_eq!(col_too_large, None);
        assert_eq!(row_too_large, None);
    }
    #[test]
    fn grid_step_returns_none_off_grid() {
        let grid = Grid::parse(SMALL_GRID, identity);

        let test_position = Position { row: 0, col: 2 };

        let move_east = grid.step(test_position, Dir4::East.offset());
        let move_south = grid.step(test_position, Dir4::South.offset());

        let expected_east: Option<Position> = None;
        let expected_south = Some(Position { row: 1, col: 2 });

        assert_eq!(move_east, expected_east);
        assert_eq!(move_south, expected_south);
    }

    #[test]
    fn neighbors_skip_off_grid_position() {
        let grid = Grid::parse(SMALL_GRID, identity);

        let top_left = Position { row: 0, col: 0 };

        let n4: HashSet<Position> = grid.neighbors4(top_left).map(|(pos, _)| pos).collect();
        let n8: HashSet<Position> = grid.neighbors8(top_left).map(|(pos, _)| pos).collect();

        let n4_expected: HashSet<Position> =
            HashSet::from([Position { row: 0, col: 1 }, Position { row: 1, col: 0 }]);
        let n8_expected: HashSet<Position> = HashSet::from([
            Position { row: 0, col: 1 },
            Position { row: 1, col: 1 },
            Position { row: 1, col: 0 },
        ]);

        assert_eq!(n4, n4_expected);
        assert_eq!(n8, n8_expected);
    }

    #[test]
    #[should_panic(expected = "must be as long as the first line")]
    fn parse_panics_on_ragged_input() {
        Grid::parse(RAGGED, identity);
    }

    #[test]
    #[should_panic(expected = "must have nonzero width")]
    fn parse_panics_on_zero_width() {
        Grid::parse("\n", identity);
    }

    #[test]
    fn parse_reads_dimensions() {
        let grid = Grid::parse(SMALL_GRID, identity);
        assert_eq!(grid.width(), 3);
        assert_eq!(grid.height(), 2);
    }

    #[test]
    fn full_like_copies_dims_and_fills_cells() {
        let grid = Grid::parse(SMALL_GRID, identity);
        let full_like = grid.full_like(false);

        assert_eq!(full_like.width(), grid.width());
        assert_eq!(full_like.height(), grid.height());
        assert!(
            full_like.iter().all(|(_, &value)| !value),
            "full_like should be all false; found at least one true value"
        );
    }

    #[test]
    fn step_returns_none_past_zero() {
        let pos = Position { row: 0, col: 0 };

        // turn north from row 0
        assert_eq!(pos.step(Dir4::North.offset()), None);

        // turn west from col 0
        assert_eq!(pos.step(Dir4::West.offset()), None);
    }

    #[test]
    fn step_applies_diagonal_offset() {
        let pos = Position { row: 1, col: 1 };
        let expected = Position { row: 2, col: 2 };

        assert_eq!(pos.step(Dir8::SouthEast.offset()), Some(expected));
    }

    #[test]
    fn turn_right_follows_all_order() {
        for (current, next) in Dir4::ALL.into_iter().circular_tuple_windows() {
            assert_eq!(current.turn_right(), next);
        }
        for (current, next) in Dir8::ALL.into_iter().circular_tuple_windows() {
            assert_eq!(current.turn_right(), next);
        }
    }

    #[test]
    fn turn_left_undoes_turn_right() {
        for dir in Dir4::ALL {
            assert_eq!(dir.turn_right().turn_left(), dir);
        }
        for dir in Dir8::ALL {
            assert_eq!(dir.turn_right().turn_left(), dir);
        }
    }

    #[test]
    fn turn_by_count_matches_repeated_turns() {
        // turning by ALL.len() in either direction returns the same direction
        // turning by 1 equals the plain turn
        for dir in Dir4::ALL {
            assert_eq!(dir.turn_right_by(Dir4::ALL.len()), dir);
            assert_eq!(dir.turn_left_by(Dir4::ALL.len()), dir);
            assert_eq!(dir.turn_right_by(1), dir.turn_right());
            assert_eq!(dir.turn_left_by(1), dir.turn_left());
        }

        for dir in Dir8::ALL {
            assert_eq!(dir.turn_right_by(Dir8::ALL.len()), dir);
            assert_eq!(dir.turn_left_by(Dir8::ALL.len()), dir);
            assert_eq!(dir.turn_right_by(1), dir.turn_right());
            assert_eq!(dir.turn_left_by(1), dir.turn_left());
        }
    }

    #[test]
    fn opposite_matches_half_turn() {
        for dir in Dir4::ALL {
            assert_eq!(dir.turn_right_by(Dir4::ALL.len() / 2), dir.opposite());
            assert_eq!(dir, dir.opposite().opposite());
        }
        for dir in Dir8::ALL {
            assert_eq!(dir.turn_right_by(Dir8::ALL.len() / 2), dir.opposite());
            assert_eq!(dir, dir.opposite().opposite());
        }
    }

    #[test]
    fn find_byte_returns_first_position() {
        assert_eq!(
            find_byte(REPEATED_BYTES, b'b'),
            Some(Position { row: 0, col: 1 })
        );
    }

    #[test]
    fn find_bytes_returns_all_positions() {
        let expected = [
            Position { row: 0, col: 1 },
            Position { row: 2, col: 2 },
            Position { row: 3, col: 0 },
        ];

        assert_eq!(
            find_bytes(REPEATED_BYTES, b'b').collect::<Vec<Position>>(),
            expected
        );
    }

    #[test]
    fn find_byte_returns_none_when_absent() {
        assert_eq!(find_byte(SMALL_GRID, b'g'), None);
    }

    #[test]
    fn find_bytes_is_empty_when_absent() {
        let mut found = find_bytes(SMALL_GRID, b'g');
        assert_eq!(found.next(), None);
    }

    #[test]
    fn iter_yields_cells_in_reading_order() {
        let expected = [
            (Position { row: 0, col: 0 }, &b'a'),
            (Position { row: 0, col: 1 }, &b'b'),
            (Position { row: 0, col: 2 }, &b'c'),
            (Position { row: 1, col: 0 }, &b'd'),
            (Position { row: 1, col: 1 }, &b'e'),
            (Position { row: 1, col: 2 }, &b'f'),
        ];
        let grid = Grid::parse(SMALL_GRID, identity);
        let yielded: Vec<(Position, &u8)> = grid.iter().collect();

        assert_eq!(yielded, expected);
    }

    #[test]
    fn offset_to_inverts_step() {
        let start = Position { row: 1, col: 2 };
        let target = Position { row: 0, col: 0 };

        let offset = start.offset_to(target);
        let expected_offset = Offset { row: -1, col: -2 };
        assert_eq!(offset, expected_offset);

        let offset_rev = target.offset_to(start);
        let expected_offset_rev = Offset { row: 1, col: 2 };
        assert_eq!(offset_rev, expected_offset_rev);

        assert_eq!(start.step(start.offset_to(target)), Some(target));
    }

    #[test]
    fn offset_rotation_matches_dir_turns() {
        for dir in Dir4::ALL {
            let offset = dir.offset();
            let offset_right = offset.rotate_right();
            let offset_left = offset.rotate_left();

            assert_eq!(offset_right, dir.turn_right().offset());
            assert_eq!(offset_left, dir.turn_left().offset());

            assert_eq!(offset.rotate_right_by(1), offset_right);
            assert_eq!(offset.rotate_left_by(1), offset_left);
        }

        // check that a 4X rotation ends up at the same position
        let offset = Offset { row: 1, col: 3 };

        let right_rot = offset.rotate_right_by(4);
        let left_rot = offset.rotate_left_by(4);

        assert_eq!(right_rot, offset);
        assert_eq!(left_rot, right_rot);
    }

    #[test]
    fn l1_ball_radius_one_is_center_and_4_neighbors() {
        let l1_ball: HashSet<Offset> = Offset::l1_ball(1).collect();
        let expected: HashSet<Offset> = std::iter::once(Offset::default())
            .chain(Dir4::ALL.map(Dir4::offset))
            .collect();
        assert_eq!(l1_ball, expected);
    }

    #[test]
    fn l1_ball_is_the_ball() {
        for radius in 0..=5 {
            let offsets: Vec<Offset> = Offset::l1_ball(radius).collect();
            let offsets_dedup: HashSet<Offset> = offsets.iter().copied().collect();
            let expected_count = (2 * radius) * (radius + 1) + 1;

            assert_eq!(offsets.len(), offsets_dedup.len()); // No duplicates
            assert_eq!(
                offsets
                    .iter()
                    .find(|offset| offset.manhattan_length() > radius),
                None
            ); // No offset's manhattan length is bigger than radius
            assert_eq!(offsets.len(), expected_count);
        }
    }

    #[test]
    fn manhattan_length_sums_abs_components() {
        let offset = Offset { row: -3, col: 4 };
        assert_eq!(offset.manhattan_length(), 7);
    }
}
