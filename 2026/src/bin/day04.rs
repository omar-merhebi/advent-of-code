use aoc::parse::byte_lines;
use itertools::Itertools;

fn main() {
    aoc::run(
        env!("CARGO_MANIFEST_DIR"),
        env!("CARGO_BIN_NAME"),
        part_1,
        part_2,
    );
}

#[derive(Clone, Copy, PartialEq)]
enum Color {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl Color {
    fn parse(byte: u8) -> Option<Self> {
        match byte {
            b'r' => Some(Self::Red),
            b'o' => Some(Self::Orange),
            b'y' => Some(Self::Yellow),
            b'g' => Some(Self::Green),
            b'b' => Some(Self::Blue),
            b'v' => Some(Self::Violet),
            b'?' => None,
            _ => panic!(
                "input should only contain characters: r, o, y, g, b, v, ?. Got {:?}",
                byte as char
            ),
        }
    }
}

type Barcode = Vec<Option<Color>>;

fn parse(input: &str) -> Vec<Barcode> {
    byte_lines(input, Color::parse)
}

fn valid_instruction(length: usize, barcode: &[Option<Color>]) -> bool {
    (0..length).all(|instruction| {
        barcode
            .iter()
            .skip(instruction)
            .step_by(length)
            .flatten()
            .all_equal()
    })
}

fn shortest_instruction(barcode: &[Option<Color>]) -> usize {
    (1..=barcode.len())
        .find(|&p| valid_instruction(p, barcode))
        .expect(
            "p = barcode length should always be valid, since then every group has one position.",
        )
}

fn reprint_cost(damaged: &[Barcode]) -> usize {
    damaged
        .iter()
        .map(|barcode| shortest_instruction(barcode))
        .sum()
}

fn part_1(input: &str) -> usize {
    let damaged = parse(input);
    reprint_cost(&damaged)
}

fn part_2(input: &str) -> usize {
    let damaged = parse(input).concat();
    shortest_instruction(&damaged)
}
