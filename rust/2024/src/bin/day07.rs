use std::collections::HashMap;

fn main() {
    aoc::run(
        env!("CARGO_MANIFEST_DIR"),
        env!("CARGO_BIN_NAME"),
        part_1,
        part_2,
    );
}

fn parse_line(line: &str) -> (u64, Vec<u64>) {
    let Some(parts) = line.split_once(":") else {
        eprintln!("could not parse line {line}");
        std::process::exit(1);
    };
    let Ok(result) = parts.0.parse::<u64>() else {
        eprintln!("could not parse {} into u64", parts.0);
        std::process::exit(1);
    };
    let nums = parts
        .1
        .split_whitespace()
        .map(|n| match n.parse::<u64>() {
            Ok(n) => n,
            Err(e) => {
                eprintln!("could not parse {n} into u64: {e}");
                std::process::exit(1);
            }
        })
        .collect();
    (result, nums)
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Operator {
    Mult,
    Add,
    Concat,
}

impl Operator {
    const ARITHMETIC: [Operator; 2] = [Operator::Mult, Operator::Add];
    const ALL: [Operator; 3] = [Operator::Mult, Operator::Add, Operator::Concat];

    fn apply(self, a: u64, b: u64) -> u64 {
        match self {
            Operator::Mult => a * b,
            Operator::Add => a + b,
            Operator::Concat => {
                let concat = format!("{a}{b}");
                match concat.parse::<u64>() {
                    Ok(n) => n,
                    Err(e) => {
                        eprintln!("could not parse concatenated value {concat} into a u64: {e}");
                        std::process::exit(1);
                    }
                }
            }
        }
    }
}

fn is_solvable(target: u64, nums: &[u64], arithmetic_only: bool) -> bool {
    can_reach(target, nums[0], &nums[1..], arithmetic_only)
}

fn can_reach(target: u64, total: u64, remaining: &[u64], arithmetic_only: bool) -> bool {
    match remaining {
        [] => target == total,
        _ if total > target => false,
        [first, rest @ ..] if arithmetic_only => Operator::ARITHMETIC
            .iter()
            .any(|&op| can_reach(target, op.apply(total, *first), rest, true)),
        [first, rest @ ..] => Operator::ALL
            .iter()
            .any(|&op| can_reach(target, op.apply(total, *first), rest, false)),
    }
}

fn parse(input: &str) -> HashMap<u64, Vec<u64>> {
    input.lines().map(parse_line).collect()
}

fn part_1(input: &str) -> u64 {
    let equations = parse(input);
    equations
        .iter()
        .filter(|&(&target, nums)| is_solvable(target, nums, true))
        .map(|(&result, _)| result)
        .sum()
}

fn part_2(input: &str) -> u64 {
    let equations = parse(input);
    equations
        .iter()
        .filter(|&(&target, nums)| is_solvable(target, nums, false))
        .map(|(&result, _)| result)
        .sum()
}
