use std::collections::HashMap;

fn main() {
    aoc::run(
        env!("CARGO_MANIFEST_DIR"),
        env!("CARGO_BIN_NAME"),
        part_1,
        part_2,
    );
}

fn parse(input: &str) -> HashMap<u64, u64> {
    let mut stones = HashMap::new();
    for num in input.split_whitespace() {
        let num_parsed = match num.parse::<u64>() {
            Ok(n) => n,
            Err(e) => {
                eprintln!("could not parse num {num} into u64: {e}");
                std::process::exit(1);
            }
        };
        *stones.entry(num_parsed).or_default() += 1;
    }
    stones
}

fn n_digits(stone: u64) -> u32 {
    if stone == 0 { 1 } else { stone.ilog10() + 1 }
}

fn split_stone(stone: u64, n_digits: u32) -> Vec<u64> {
    // ensure that n_digits is even
    debug_assert!(
        n_digits.is_multiple_of(2),
        "n_digits must be even! got: {n_digits} digits"
    );
    // power of 10 needed to split the number in two halves
    let divisor: u64 = 10_u64.pow(n_digits / 2);
    vec![stone / divisor, stone % divisor]
}

fn apply_rule(stone: u64) -> Vec<u64> {
    if stone == 0 {
        return vec![1];
    }
    let digits = n_digits(stone);
    if digits.is_multiple_of(2) {
        return split_stone(stone, digits);
    }
    vec![stone * 2024]
}

fn blink_once(stones: &HashMap<u64, u64>) -> HashMap<u64, u64> {
    let mut result = HashMap::new();
    for (&stone, &count) in stones {
        let new = apply_rule(stone);
        for new_stone in new {
            *result.entry(new_stone).or_default() += count;
        }
    }
    result
}

fn blink(mut stones: HashMap<u64, u64>, times: u64) -> HashMap<u64, u64> {
    for _ in 0..times {
        stones = blink_once(&stones);
    }
    stones
}

fn num_stones(stones: &HashMap<u64, u64>) -> u64 {
    stones.values().sum()
}

fn part_1(input: &str) -> u64 {
    let stones = blink(parse(input), 25);
    num_stones(&stones)
}

fn part_2(input: &str) -> u64 {
    let stones = blink(parse(input), 75);
    num_stones(&stones)
}
