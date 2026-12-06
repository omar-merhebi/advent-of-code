use aoc::math::n_digits;
use std::collections::HashSet;

fn main() {
    aoc::run(
        env!("CARGO_MANIFEST_DIR"),
        env!("CARGO_BIN_NAME"),
        part_1,
        part_2,
    );
}

#[derive(Debug)]
enum Button {
    Append { value: u64 },
    Multiply { by: u64 },
    Divide { by: u64 },
    Replace { value: u64, with: u64 },
    Octal,
    Backspace,
}

impl Button {
    fn press(&self, current: u64, digit_limit: Option<u32>) -> u64 {
        let result = match self {
            Self::Append { value } => 10_u64.pow(n_digits(*value)) * current + value,
            Self::Multiply { by } => current * by,
            Self::Divide { by } => current / by,
            Self::Replace { value, with } => replace_value(current, *value, *with),
            Self::Octal => to_octal(current),
            Self::Backspace => current / 10,
        };
        if digit_limit.is_some_and(|limit| n_digits(result) > limit) {
            current
        } else {
            result
        }
    }
}

fn to_octal(value: u64) -> u64 {
    if value == 0 {
        return 0;
    }
    let mut n = value;
    let mut result = 0;
    let mut multiplier = 1;
    while n > 0 {
        let rem = n % 8;
        result += rem * multiplier;
        multiplier *= 10;
        n /= 8;
    }
    result
}

fn replace_value(current: u64, value: u64, with: u64) -> u64 {
    let current_str = current.to_string();
    let value_str = value.to_string();
    let with_str = with.to_string();
    current_str
        .replace(&value_str, &with_str)
        .parse()
        .expect("the stringified value should parse back into a u64")
}

fn parse(input: &str) -> Vec<Button> {
    input
        .split_whitespace()
        .map(|token| {
            token
                .strip_prefix("[")
                .and_then(|token| token.strip_suffix("]"))
                .expect("input should be wrapped in [ and ] characters")
        })
        .map(|token| {
            if let Some(n) = token.strip_prefix("*") {
                Button::Multiply {
                    by: n.parse().expect("multiply button should have a number"),
                }
            } else if let Some(n) = token.strip_prefix("/") {
                Button::Divide {
                    by: n.parse().expect("divide button should have a number"),
                }
            } else if let Some((value, with)) = token.split_once("->") {
                Button::Replace {
                    value: value
                        .parse()
                        .expect("replace button should have a number before ->"),
                    with: with
                        .parse()
                        .expect("replace button should have a number after ->"),
                }
            } else if token == "oct" {
                Button::Octal
            } else if token == "bksp" {
                Button::Backspace
            } else {
                Button::Append {
                    value: token
                        .parse()
                        .expect("by this point, the token should be a plain number"),
                }
            }
        })
        .collect()
}

fn possible_values(buttons: &[Button], digit_limit: Option<u32>, press_limit: Option<u32>) -> u64 {
    let mut distinct_vals: HashSet<u64> = HashSet::from([0]);
    let mut previous_level: HashSet<u64> = HashSet::from([0]);
    let mut presses = 0;
    while !previous_level.is_empty() && press_limit.is_none_or(|limit| presses < limit) {
        let current_level: HashSet<u64> = previous_level
            .iter()
            .flat_map(|&val| {
                buttons
                    .iter()
                    .map(move |button| button.press(val, digit_limit))
            })
            .filter(|result| !distinct_vals.contains(result))
            .collect();
        distinct_vals.extend(&current_level);
        previous_level = current_level;
        presses += 1;
    }
    distinct_vals.iter().sum()
}

fn part_1(input: &str) -> u64 {
    let buttons = parse(input);
    possible_values(&buttons, None, Some(3))
}

fn part_2(input: &str) -> u64 {
    let buttons = parse(input);
    possible_values(&buttons, Some(4), None)
}
