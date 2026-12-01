use ::regex::Regex;

fn main() {
    aoc::run(
        env!("CARGO_MANIFEST_DIR"),
        env!("CARGO_BIN_NAME"),
        part_1,
        part_2,
    );
}

fn parse(input: &str) -> Vec<(u64, u64)> {
    let re = Regex::new(r"mul\((\d{1,3}),(\d{1,3})\)").expect("pattern is valid.");
    re.captures_iter(input)
        .map(|caps| {
            let (_, [left, right]) = caps.extract();
            (
                left.parse::<u64>().expect("pattern matched digits"),
                right.parse::<u64>().expect("pattern matched digits"),
            )
        })
        .collect()
}

fn parse_enabled(input: &str) -> Vec<(u64, u64)> {
    let re = Regex::new(r"mul\((\d{1,3}),(\d{1,3})\)|don't\(\)|do\(\)").expect("pattern is valid.");

    let mut enabled = true;
    let mut muls: Vec<(u64, u64)> = Vec::new();
    for caps in re.captures_iter(input) {
        match &caps[0] {
            "do()" => enabled = true,
            "don't()" => enabled = false,
            _ if enabled => {
                let left = caps[1].parse::<u64>().expect("pattern matched digits");
                let right = caps[2].parse::<u64>().expect("pattern matched digits");
                muls.push((left, right));
            }
            _ => {}
        };
    }
    muls
}

fn part_1(input: &str) -> u64 {
    parse(input).iter().map(|(l, r)| l * r).sum()
}

fn part_2(input: &str) -> u64 {
    parse_enabled(input).iter().map(|(l, r)| l * r).sum()
}
