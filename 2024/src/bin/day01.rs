use std::collections::HashMap;

fn main() {
    aoc::run(
        env!("CARGO_MANIFEST_DIR"),
        env!("CARGO_BIN_NAME"),
        part_1,
        part_2,
    );
}

fn parse(input: &str) -> (Vec<i32>, Vec<i32>) {
    input
        .lines()
        .filter_map(|line| {
            let mut parts = line.split_whitespace();

            let left = parts.next()?.parse::<i32>().ok()?;
            let right = parts.next()?.parse::<i32>().ok()?;

            Some((left, right))
        })
        .unzip()
}

fn part_1(input: &str) -> u64 {
    let (mut left, mut right) = parse(input);
    left.sort();
    right.sort();
    left.iter()
        .zip(right.iter())
        .map(|(l, r)| l.abs_diff(*r) as u64)
        .sum()
}

fn part_2(input: &str) -> u64 {
    let (left, right) = parse(input);
    let mut right_counts: HashMap<i32, usize> = HashMap::new();

    for &num in &right {
        *right_counts.entry(num).or_insert(0) += 1;
    }
    let mut similarity: u64 = 0;
    for &num in &left {
        let count = right_counts.get(&num).unwrap_or(&0);
        similarity += num as u64 * *count as u64;
    }
    similarity
}
