fn main() {
    aoc::run(
        env!("CARGO_MANIFEST_DIR"),
        env!("CARGO_BIN_NAME"),
        part_1,
        part_2,
    );
}

#[derive(Clone, Copy)]
enum Op {
    Add,
    Subtract,
}

#[derive(Clone, Copy)]
enum Conditional {
    GreaterThan,
    LessThan,
}

#[derive(Clone, Copy)]
struct Operation {
    op: Op,
    value: i64,
}

impl Operation {
    fn parse(input: &str) -> Self {
        let (op, value) = match input.split_once(" + ") {
            Some((_, value)) => (Op::Add, value),
            None => {
                let (value, _) = input.split_once(" - ").expect(
                    "if an instruction does not contain ' + ', then it should contain ' - '",
                );
                (Op::Subtract, value)
            }
        };

        let value = parse_value(value);
        Self { op, value }
    }

    fn apply(&self, acc: i64) -> i64 {
        match self.op {
            Op::Add => self.value + acc,
            Op::Subtract => self.value - acc,
        }
    }

    fn apply_bin(&self, bin: Bin) -> Bin {
        match self.op {
            Op::Add => Bin {
                lo: bin.lo.map(|lo| lo + self.value),
                hi: bin.hi.map(|hi| hi + self.value),
                count: bin.count,
            },
            Op::Subtract => Bin {
                lo: bin.hi.map(|hi| self.value - hi),
                hi: bin.lo.map(|lo| self.value - lo),
                count: bin.count,
            },
        }
    }
}

#[derive(Clone, Copy)]
struct Comparison {
    conditional: Conditional,
    value: i64,
}

impl Comparison {
    fn parse(input: &str) -> Self {
        let (conditional, value) = match input.split_once(" < ") {
            Some((_, value)) => (Conditional::LessThan, value),
            None => {
                let (_, value) = input
                    .split_once(" > ")
                    .expect("if a line contains a conditional statement and does not contain ' < ', then it should contain ' > '");
                (Conditional::GreaterThan, value)
            }
        };
        let value = parse_value(value);
        Self { conditional, value }
    }

    fn check(&self, acc: i64) -> bool {
        match self.conditional {
            Conditional::GreaterThan => acc > self.value,
            Conditional::LessThan => acc < self.value,
        }
    }

    fn passing_range(&self) -> (Option<i64>, Option<i64>) {
        match self.conditional {
            Conditional::GreaterThan => (Some(self.value + 1), None),
            Conditional::LessThan => (None, Some(self.value - 1)),
        }
    }

    fn failing_range(&self) -> (Option<i64>, Option<i64>) {
        match self.conditional {
            Conditional::GreaterThan => (None, Some(self.value)),
            Conditional::LessThan => (Some(self.value), None),
        }
    }
}

#[derive(Clone, Copy)]
struct Instruction {
    operation: Operation,
    comparison: Option<Comparison>,
}

impl Instruction {
    fn parse(input: &str) -> Self {
        let input = input
            .strip_prefix("acc = ")
            .expect("every line should have a 'acc = ' prefix");
        let (operation, comparison) = match input.split_once(" if ") {
            Some((operation, comparison)) => (operation, Some(comparison)),
            None => (input, None),
        };
        let operation = Operation::parse(operation);
        let comparison = comparison.map(Comparison::parse);
        Self {
            operation,
            comparison,
        }
    }

    fn apply(&self, acc: i64) -> i64 {
        if self.should_run(acc) {
            self.operation.apply(acc)
        } else {
            acc
        }
    }

    fn should_run(&self, candidate: i64) -> bool {
        self.comparison.is_none_or(|comp| comp.check(candidate))
    }

    fn apply_bin(&self, bin: Bin) -> [Option<Bin>; 2] {
        // idx 0: run part
        // idx 1: skip part
        match self.comparison {
            None => [Some(self.operation.apply_bin(bin)), None],
            Some(comp) => [
                bin.clip(comp.passing_range())
                    .map(|clipped| self.operation.apply_bin(clipped)),
                bin.clip(comp.failing_range()),
            ],
        }
    }
}

#[derive(Clone, Copy)]
struct Bin {
    lo: Option<i64>, // None = -inf, inclusive
    hi: Option<i64>, // None = +inf, inclusive
    count: u64,      // number of starting ids in each value in this span
}

impl Bin {
    fn clip(&self, range: (Option<i64>, Option<i64>)) -> Option<Self> {
        let (lo, hi) = range;
        let new_lo = lo.max(self.lo);
        let new_hi = match (hi, self.hi) {
            // handle None = +inf here (min() will give None as the min if it's present),
            // which is incorrect in our case
            (Some(hi_1), Some(hi_2)) => Some(hi_1.min(hi_2)),
            (Some(hi), None) | (None, Some(hi)) => Some(hi),
            (None, None) => None,
        };
        if let (Some(lo), Some(hi)) = (new_lo, new_hi)
            && lo > hi
        {
            return None;
        }
        Some(Self {
            lo: new_lo,
            hi: new_hi,
            count: self.count,
        })
    }
}

fn merge(bins: &[Bin]) -> Vec<Bin> {
    let mut events: Vec<(Option<i64>, i128)> = Vec::new();
    for bin in bins {
        events.push((bin.lo, i128::from(bin.count)));
        if let Some(hi) = bin.hi {
            events.push((Some(hi + 1), -i128::from(bin.count)));
        }
    }
    events.sort_unstable();
    let mut by_position = events
        .chunk_by(|a, b| a.0 == b.0)
        .map(|events| {
            let position = events[0].0;
            let delta: i128 = events.iter().map(|(_, d)| d).sum();

            (position, delta)
        })
        .peekable();

    let mut new_bins = Vec::new();
    let mut running_total: i128 = 0;
    while let Some((lo, delta)) = by_position.next() {
        let hi = by_position
            .peek()
            .and_then(|&(next, _)| next.map(|next| next - 1));
        running_total += delta;
        if running_total > 0 {
            let count = u64::try_from(running_total).expect("the running total should fit in u64");
            new_bins.push(Bin { lo, hi, count });
        }
    }
    new_bins
}

fn count_inputs(acc: i64, instructions: &[Instruction]) -> u64 {
    let initial_bin = vec![Bin {
        lo: None,
        hi: None,
        count: 1,
    }];
    let bins = instructions.iter().fold(initial_bin, |bins, instruction| {
        let new_bins: Vec<Bin> = bins
            .iter()
            .flat_map(|&bin| instruction.apply_bin(bin))
            .flatten()
            .collect();
        merge(&new_bins)
    });
    bins.iter()
        .find_map(|&bin| bin.clip((Some(acc), Some(acc))))
        .map_or(0, |bin| bin.count)
}

fn parse_value(input: &str) -> i64 {
    input
        .parse()
        .expect("values in lines should parse into i64")
}

fn parse(input: &str) -> Vec<Instruction> {
    input.lines().map(Instruction::parse).collect()
}

const ACC_START: i64 = 2026;

fn part_1(input: &str) -> i64 {
    let program = parse(input);
    program
        .iter()
        .fold(ACC_START, |acc, instruction| instruction.apply(acc))
}

fn part_2(input: &str) -> u64 {
    let program = parse(input);
    count_inputs(ACC_START, &program)
}
