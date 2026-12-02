use itertools::Itertools;
use std::convert::TryFrom;
use std::iter::once;

fn main() {
    aoc::run(
        env!("CARGO_MANIFEST_DIR"),
        env!("CARGO_BIN_NAME"),
        part_1,
        part_2,
    );
}

#[derive(Clone, Copy)]
enum Color {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl TryFrom<u32> for Color {
    type Error = String;

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Red),
            1 => Ok(Self::Orange),
            2 => Ok(Self::Yellow),
            3 => Ok(Self::Green),
            4 => Ok(Self::Blue),
            5 => Ok(Self::Violet),
            _ => Err(format!("color value, {value}, is not valid (must be 0-5).")),
        }
    }
}

impl Color {
    const COUNT: i32 = 6;
    fn parse(byte: u8) -> Self {
        match byte {
            b'r' => Self::Red,
            b'o' => Self::Orange,
            b'y' => Self::Yellow,
            b'g' => Self::Green,
            b'b' => Self::Blue,
            b'v' => Self::Violet,
            _ => panic!(
                "input should only contain characters: r, o, y, g, b, v. Got {:?}",
                byte as char
            ),
        }
    }
    fn distance_to(self, next: Self) -> u32 {
        let raw_dist = (next as i32 - self as i32).rem_euclid(Self::COUNT);
        match raw_dist {
            0 => Self::COUNT as u32,
            _ => u32::try_from(raw_dist)
                .expect("rem_euclid with a positive divisor is never negative"),
        }
    }
    fn at_distance(self, k: u32) -> Self {
        let discriminant = (self as u32 + k) % Self::COUNT as u32;
        Self::try_from(discriminant)
            .expect("a value % Color::COUNT should always be a valid discriminant (0-5)")
    }
}

type ColorCounts = [u32; Color::COUNT as usize];

fn execute_program(program: impl Iterator<Item = Color>) -> u32 {
    once(Color::Red)
        .chain(program)
        .tuple_windows()
        .map(|(a, b)| a.distance_to(b))
        .sum()
}

fn color_counts(program: impl Iterator<Item = Color>) -> ColorCounts {
    let mut counts = [0; Color::COUNT as usize];
    for color in program {
        counts[color as usize] += 1;
    }
    counts
}

fn furthest_available(current: Color, color_counts: &ColorCounts) -> Option<Color> {
    (1..=Color::COUNT as u32)
        .rev()
        .map(|k| current.at_distance(k))
        .find(|&color| color_counts[color as usize] > 0)
}

fn rearrange_program(mut color_counts: ColorCounts) -> Vec<Color> {
    let mut current = Color::Red;
    let mut program = Vec::new();
    while let Some(next) = furthest_available(current, &color_counts) {
        color_counts[next as usize] -= 1;
        program.push(next);
        current = next;
    }
    program
}

fn parse(input: &str) -> impl Iterator<Item = Color> {
    input.bytes().map(Color::parse)
}

fn part_1(input: &str) -> u32 {
    let program = parse(input);
    execute_program(program)
}

fn part_2(input: &str) -> u32 {
    let program = parse(input);
    let counts = color_counts(program);
    let new_program = rearrange_program(counts);
    execute_program(new_program.into_iter())
}
