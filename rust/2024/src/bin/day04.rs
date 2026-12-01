fn main() {
    aoc::run(
        env!("CARGO_MANIFEST_DIR"),
        env!("CARGO_BIN_NAME"),
        part_1,
        part_2,
    );
}

const STEPS: [(isize, isize); 8] = [
    // (row, column)
    (0, -1),
    (0, 1),
    (1, -1),
    (1, 0),
    (1, 1),
    (-1, -1),
    (-1, 0),
    (-1, 1),
];

fn parse(input: &str) -> Vec<Vec<u8>> {
    input.lines().map(|line| line.as_bytes().to_vec()).collect()
}

fn letter_at(grid: &[Vec<u8>], r: usize, c: usize, step: (isize, isize)) -> Option<u8> {
    let (dr, dc) = step;
    let r = r.checked_add_signed(dr)?;
    let c = c.checked_add_signed(dc)?;
    let row = grid.get(r)?;
    row.get(c).copied()
}

fn count_xmas_at(grid: &[Vec<u8>], r: usize, c: usize) -> usize {
    STEPS
        .iter()
        .filter(|&&(dr, dc)| {
            (1..=3)
                .zip(b"MAS")
                .all(|(k, &letter)| letter_at(grid, r, c, (dr * k, dc * k)) == Some(letter))
        })
        .count()
}

const X_MAS_STEPS: [[(isize, isize); 2]; 2] = [[(-1, -1), (1, 1)], [(-1, 1), (1, -1)]];

fn is_x_mas(grid: &[Vec<u8>], r: usize, c: usize) -> bool {
    X_MAS_STEPS.iter().all(|&diagonal| {
        let first = letter_at(grid, r, c, diagonal[0]);
        let second = letter_at(grid, r, c, diagonal[1]);
        matches!(
            (first, second),
            (Some(b'M'), Some(b'S')) | (Some(b'S'), Some(b'M'))
        )
    })
}

fn part_1(input: &str) -> usize {
    let grid = parse(input);
    let mut total = 0;
    for (r, row) in grid.iter().enumerate() {
        for (c, &byte) in row.iter().enumerate() {
            if byte == b'X' {
                total += count_xmas_at(&grid, r, c);
            }
        }
    }
    total
}

fn part_2(input: &str) -> usize {
    let grid = parse(input);
    let mut total = 0;
    for (r, row) in grid.iter().enumerate() {
        for (c, &byte) in row.iter().enumerate() {
            if byte == b'A' && is_x_mas(&grid, r, c) {
                total += 1;
            }
        }
    }
    total
}
