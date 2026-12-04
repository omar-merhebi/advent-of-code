use aoc::grid::{Grid, Position};
use itertools::Itertools;

fn main() {
    aoc::run(
        env!("CARGO_MANIFEST_DIR"),
        env!("CARGO_BIN_NAME"),
        part_1,
        part_2,
    );
}

struct Forest {
    grid: Grid<bool>,
    trees: Vec<Position>,
}

impl Forest {
    fn forms_square(&self, a: Position, b: Position) -> bool {
        let offset = a.offset_to(b);
        let offset_rotated = offset.rotate_right();

        let corner_from_a = a
            .step(offset_rotated)
            .is_some_and(|pos| self.grid.is_true(pos));

        let corner_from_b = b
            .step(offset_rotated)
            .is_some_and(|pos| self.grid.is_true(pos));

        corner_from_a && corner_from_b
    }

    fn count_aligned_squares(&self) -> usize {
        self.trees
            .iter()
            .array_combinations()
            .filter(|&[&current, &next]| {
                (current.row == next.row) && self.forms_square(current, next)
            })
            .count()
    }

    fn count_rotated_squares(&self) -> usize {
        self.trees
            .iter()
            .array_combinations()
            .filter(|&[&current, &next]| self.forms_square(current, next))
            .count()
            / 2 // halve because two adjacent edges will find each square and double the count
    }
}

fn parse(input: &str) -> Forest {
    let grid = Grid::parse(input, |byte| byte == b'#');
    let trees = grid
        .iter()
        .filter_map(|(pos, &is_tree)| is_tree.then_some(pos))
        .collect();
    Forest { grid, trees }
}

fn part_1(input: &str) -> usize {
    let forest = parse(input);
    forest.count_aligned_squares()
}

fn part_2(input: &str) -> usize {
    let forest = parse(input);
    forest.count_rotated_squares()
}
