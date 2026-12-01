fn main() {
    aoc::run(
        env!("CARGO_MANIFEST_DIR"),
        env!("CARGO_BIN_NAME"),
        part_1,
        part_2,
    );
}

fn parse(input: &str) -> Vec<Vec<i32>> {
    input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            line.split_whitespace()
                .map(|s| match s.parse::<i32>() {
                    Ok(n) => n,
                    Err(e) => {
                        eprintln!("Unable to parse num {s} into i32: {e}");
                        std::process::exit(1);
                    }
                })
                .collect()
        })
        .collect()
}

fn differences(report: &[i32]) -> Vec<i32> {
    report.windows(2).map(|pair| pair[1] - pair[0]).collect()
}

fn is_safe(report: &[i32]) -> bool {
    let differences = differences(report);

    let safe_increasing = differences.iter().all(|&d| (1..=3).contains(&d));
    let safe_decreasing = differences.iter().all(|&d| (-3..=-1).contains(&d));
    safe_increasing || safe_decreasing
}

fn is_safe_dampened(report: &[i32]) -> bool {
    if is_safe(report) {
        return true;
    }
    for i in 0..report.len() {
        let mut dampened = report.to_vec();
        dampened.remove(i);
        if is_safe(&dampened) {
            return true;
        }
    }
    false
}

fn part_1(input: &str) -> usize {
    let reports = parse(input);
    reports.iter().filter(|&r| is_safe(r)).count()
}

fn part_2(input: &str) -> usize {
    let reports = parse(input);
    reports.iter().filter(|&r| is_safe_dampened(r)).count()
}
