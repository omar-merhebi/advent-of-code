use itertools::Itertools;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

fn main() {
    aoc::run(
        env!("CARGO_MANIFEST_DIR"),
        env!("CARGO_BIN_NAME"),
        part_1,
        part_2,
    );
}

fn parse(input: &str) -> Vec<u32> {
    input
        .lines()
        .map(|line| {
            line.parse::<u32>()
                .expect("input should be one integer per line")
        })
        .collect()
}

fn top_n_by_key<K: Ord>(ids: &[u32], n: usize, key: impl Fn(usize) -> K) -> Option<Vec<u32>> {
    let counts: HashMap<u32, usize> = ids.iter().copied().counts();
    let mut heap: BinaryHeap<(K, u32)> = counts
        .into_iter()
        .map(|(id, count)| (key(count), id))
        .collect();
    let mut top_n = Vec::new();
    while top_n.len() < n {
        let (_, next_id) = heap.pop()?;
        top_n.push(next_id);
    }
    Some(top_n)
}

fn top_n(ids: &[u32], n: usize) -> Option<Vec<u32>> {
    top_n_by_key(ids, n, |count| count)
}

fn bottom_n(ids: &[u32], n: usize) -> Option<Vec<u32>> {
    top_n_by_key(ids, n, Reverse)
}

fn product_of(ids: &[u32], select: fn(&[u32], usize) -> Option<Vec<u32>>) -> u32 {
    let Some(selected) = select(ids, 3) else {
        eprintln!("the parsed list of ids has fewer than 3 distinct ids");
        std::process::exit(1);
    };
    selected.iter().copied().product()
}

fn part_1(input: &str) -> u32 {
    let ids = parse(input);
    product_of(&ids, top_n)
}

fn part_2(input: &str) -> u32 {
    let ids = parse(input);
    product_of(&ids, bottom_n)
}
