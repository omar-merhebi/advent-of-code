use std::cmp::Ordering;
use std::collections::HashSet;

fn main() {
    aoc::run(
        env!("CARGO_MANIFEST_DIR"),
        env!("CARGO_BIN_NAME"),
        part_1,
        part_2,
    );
}

fn parse_rule(line: &str) -> (u32, u32) {
    let Some((before, after)) = line.split_once("|") else {
        eprintln!("could not split {line} by delimiter '|'");
        std::process::exit(1);
    };
    let before = match before.parse::<u32>() {
        Ok(n) => n,
        Err(e) => {
            eprintln!("could not parse {before} into u32: {e}");
            std::process::exit(1);
        }
    };
    let after = match after.parse::<u32>() {
        Ok(n) => n,
        Err(e) => {
            eprintln!("could not parse {after} into u32: {e}");
            std::process::exit(1);
        }
    };
    (before, after)
}

fn parse(input: &str) -> (HashSet<(u32, u32)>, Vec<Vec<u32>>) {
    let Some((rules, updates)) = input.split_once("\n\n") else {
        eprintln!("no blank line found in input text");
        std::process::exit(1);
    };

    let rules: HashSet<(u32, u32)> = rules.lines().map(parse_rule).collect();

    let updates = updates
        .lines()
        .map(|line| {
            line.split(",")
                .map(|num| match num.parse::<u32>() {
                    Ok(n) => n,
                    Err(e) => {
                        eprintln!("could not parse {num} into u32: {e}");
                        std::process::exit(1);
                    }
                })
                .collect()
        })
        .collect();

    (rules, updates)
}

fn is_ordered(update: &[u32], rules: &HashSet<(u32, u32)>) -> bool {
    update.iter().enumerate().all(|(i, &num1)| {
        update[i + 1..]
            .iter()
            .all(|&num2| !rules.contains(&(num2, num1)))
    })
}

fn part_1(input: &str) -> u32 {
    let (rules, updates) = parse(input);
    updates
        .iter()
        .filter(|update| is_ordered(update, &rules))
        .map(|v| v[v.len() / 2])
        .sum()
}

fn part_2(input: &str) -> u32 {
    let (rules, updates) = parse(input);
    updates
        .into_iter()
        .filter(|update| !is_ordered(update, &rules))
        .map(|mut update| {
            update.sort_by(|&a, &b| {
                if rules.contains(&(a, b)) {
                    Ordering::Less
                } else if rules.contains(&(b, a)) {
                    Ordering::Greater
                } else {
                    Ordering::Equal
                }
            });
            update[update.len() / 2]
        })
        .sum()
}
