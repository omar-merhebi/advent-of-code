use regex::Regex;

fn main() {
    aoc::run(
        env!("CARGO_MANIFEST_DIR"),
        env!("CARGO_BIN_NAME"),
        part_1,
        part_2,
    );
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Position {
    x: i64,
    y: i64,
}

impl Position {
    fn parse(x: &str, y: &str) -> Self {
        Position {
            x: x.parse()
                .expect("coord with a max of 9 digits parses into u64"),
            y: y.parse()
                .expect("coord with a max of 9 digits parses into u64"),
        }
    }
    fn determinant(self, other: Position) -> i64 {
        (self.x * other.y) - (other.x * self.y)
    }
}

#[derive(Clone, Copy, Debug)]
struct Machine {
    a: Position,
    b: Position,
    prize: Position,
}

impl Machine {
    fn winning_presses(self) -> Option<Presses> {
        // Cramer's Rule
        let det = self.a.determinant(self.b);
        let det_a = self.prize.determinant(self.b);
        let det_b = self.a.determinant(self.prize);
        let a = u64::try_from((det_a % det == 0).then_some(det_a / det)?).ok()?;
        let b = u64::try_from((det_b % det == 0).then_some(det_b / det)?).ok()?;
        Some(Presses { a, b })
    }
}

#[derive(Clone, Copy, Debug)]
struct Presses {
    a: u64,
    b: u64,
}

impl Presses {
    fn cost(self) -> u64 {
        3 * self.a + self.b
    }
}

fn parse(input: &str) -> Vec<Machine> {
    let re = Regex::new(concat!(
        r"Button A: X\+([0-9]{1,9}), Y\+([0-9]{1,9})\n",
        r"Button B: X\+([0-9]{1,9}), Y\+([0-9]{1,9})\n",
        r"Prize: X=([0-9]{1,9}), Y=([0-9]{1,9})",
    ))
    .expect("pattern is valid");

    re.captures_iter(input)
        .map(|caps| {
            let (_, [a_x, a_y, b_x, b_y, prize_x, prize_y]) = caps.extract();
            Machine {
                a: Position::parse(a_x, a_y),
                b: Position::parse(b_x, b_y),
                prize: Position::parse(prize_x, prize_y),
            }
        })
        .collect()
}

const OFFSET: i64 = 10_i64.pow(13);

fn offset(machines: &mut [Machine]) {
    for machine in machines {
        machine.prize.x += OFFSET;
        machine.prize.y += OFFSET;
    }
}

fn total_tokens(machines: &[Machine]) -> u64 {
    machines
        .iter()
        .filter_map(|machine| machine.winning_presses())
        .map(Presses::cost)
        .sum()
}

fn part_1(input: &str) -> u64 {
    let machines = parse(input);
    total_tokens(&machines)
}

fn part_2(input: &str) -> u64 {
    let mut machines = parse(input);
    offset(&mut machines);
    total_tokens(&machines)
}
