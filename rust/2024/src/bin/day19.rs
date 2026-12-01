use std::collections::{HashMap, HashSet};

fn main() {
    aoc::run(
        env!("CARGO_MANIFEST_DIR"),
        env!("CARGO_BIN_NAME"),
        part_1,
        part_2,
    );
}

struct Towels {
    towels: HashSet<String>,
    longest: usize,
}

impl Towels {
    fn can_make(&self, design: &str) -> bool {
        if design.is_empty() {
            return true;
        }
        (1..=self.longest.min(design.len())).any(|len| {
            let (candidate, remaining) = design.split_at(len);
            self.towels.contains(candidate) && self.can_make(remaining)
        })
    }
    fn all_options(&self, design: &str, counts: &mut HashMap<String, u64>) -> u64 {
        if design.is_empty() {
            return 1;
        }
        if let Some(count) = counts.get(design).copied() {
            return count;
        }
        let count: u64 = (1..=self.longest.min(design.len()))
            .map(|len| {
                let (candidate, remaining) = design.split_at(len);
                if self.towels.contains(candidate) {
                    self.all_options(remaining, counts)
                } else {
                    0
                }
            })
            .sum();
        counts.insert(design.to_string(), count);
        count
    }
}

fn valid_designs(towels: &Towels, designs: &[&str]) -> usize {
    designs
        .iter()
        .filter(|design| towels.can_make(design))
        .count()
}

fn all_options(towels: &Towels, designs: &[&str]) -> u64 {
    designs
        .iter()
        .map(|&design| towels.all_options(design, &mut HashMap::new()))
        .sum()
}

fn parse(input: &str) -> (Towels, Vec<&str>) {
    let (towels, designs) = input
        .split_once("\n\n")
        .expect("input should have a blank line to separate the two halves of the input");
    let towels: HashSet<String> = towels.split(", ").map(|towel| towel.to_string()).collect();
    let longest = towels
        .iter()
        .map(|towel| towel.len())
        .max()
        .expect("the first line has at least one towel");
    let designs: Vec<&str> = designs.split_whitespace().collect();
    (Towels { towels, longest }, designs)
}

fn part_1(input: &str) -> usize {
    let (towels, designs) = parse(input);
    valid_designs(&towels, &designs)
}

fn part_2(input: &str) -> u64 {
    let (towels, designs) = parse(input);
    all_options(&towels, &designs)
}
