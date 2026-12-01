use itertools::Itertools;
use regex::Regex;

fn main() {
    aoc::run(
        env!("CARGO_MANIFEST_DIR"),
        env!("CARGO_BIN_NAME"),
        part_1,
        part_2,
    );
}

#[derive(Clone, Hash, Debug)]
struct Computer {
    a: u64,
    b: u64,
    c: u64,
    pointer: usize,
    out: Vec<u8>,
}

impl Computer {
    fn execute(&mut self, instruction: OpCode, operand: u8) {
        let mut next_pointer = self.pointer + 2;
        match instruction {
            OpCode::Adv => {
                self.a = self.divide_a(operand);
            }
            OpCode::Bxl => {
                self.b ^= u64::from(operand);
            }
            OpCode::Bst => {
                self.b = self.combo(operand) % 8;
            }
            OpCode::Jnz if self.a == 0 => {}
            OpCode::Jnz => {
                next_pointer = usize::from(operand);
            }
            OpCode::Bxc => {
                self.b ^= self.c;
            }
            OpCode::Out => {
                let out = u8::try_from(self.combo(operand) % 8).expect("%8 should be 0-7");
                self.out.push(out);
            }
            OpCode::Bdv => {
                self.b = self.divide_a(operand);
            }
            OpCode::Cdv => {
                self.c = self.divide_a(operand);
            }
        };
        self.pointer = next_pointer;
    }

    fn divide_a(&self, operand: u8) -> u64 {
        u32::try_from(self.combo(operand))
            .ok()
            .and_then(|shift| self.a.checked_shr(shift))
            .unwrap_or(0)
    }

    fn combo(&self, operand: u8) -> u64 {
        match operand {
            0..=3 => u64::from(operand),
            4 => self.a,
            5 => self.b,
            6 => self.c,
            _ => {
                unreachable!("valid programs never include a digit higher than 6 as the operand")
            }
        }
    }
}

#[derive(Clone, Copy, Hash, Debug)]
enum OpCode {
    Adv,
    Bxl,
    Bst,
    Jnz,
    Bxc,
    Out,
    Bdv,
    Cdv,
}

impl TryFrom<u8> for OpCode {
    type Error = String;

    fn try_from(number: u8) -> Result<Self, Self::Error> {
        match number {
            0 => Ok(Self::Adv),
            1 => Ok(Self::Bxl),
            2 => Ok(Self::Bst),
            3 => Ok(Self::Jnz),
            4 => Ok(Self::Bxc),
            5 => Ok(Self::Out),
            6 => Ok(Self::Bdv),
            7 => Ok(Self::Cdv),
            _ => Err(format!("invalid opcode: {number}")),
        }
    }
}

fn parse(input: &str) -> (Computer, Vec<u8>) {
    let re = Regex::new(concat!(
        r"Register A: ([0-9]+)\n",
        r"Register B: ([0-9]+)\n",
        r"Register C: ([0-9]+)\n",
        r"\n",
        r"Program: ([0-9,]+)"
    ))
    .expect("the pattern should be valid");

    let Some(caps) = re.captures(input) else {
        eprintln!("regex pattern did not match on input");
        std::process::exit(1);
    };
    let (_, [a, b, c, program]) = caps.extract();
    let program: Vec<u8> = program
        .split(",")
        .map(|value| {
            value
                .parse::<u8>()
                .expect("program digits should parse to u8")
        })
        .collect();

    let [a, b, c] = [a, b, c].map(|register| {
        register
            .parse::<u64>()
            .expect("register inputs should parse into u64")
    });

    let computer = Computer {
        a,
        b,
        c,
        pointer: 0,
        out: Vec::new(),
    };
    (computer, program)
}

fn execute_program(computer: &mut Computer, program: &[u8]) {
    let end = program.len();
    while computer.pointer + 1 < end {
        let opcode = OpCode::try_from(program[computer.pointer]).expect("opcode should be 0-7");
        computer.execute(opcode, program[computer.pointer + 1]);
    }
}

fn lowest_a(computer: &Computer, program: &[u8], current_a: u64) -> Option<u64> {
    let n_digits = program.len();
    let start: u64 = match current_a {
        0 => 1,
        _ => 0,
    };
    for num in start..=7 {
        let try_a = current_a * 8 + num;
        let mut try_computer = Computer {
            a: try_a,
            ..computer.clone()
        };
        execute_program(&mut try_computer, program);
        if program.ends_with(&try_computer.out) {
            if try_computer.out.len() == n_digits {
                return Some(try_a);
            } else {
                let Some(found) = lowest_a(computer, program, try_a) else {
                    continue;
                };
                return Some(found);
            }
        }
    }
    None
}

fn format_output(output: &[u8]) -> String {
    output.iter().join(",")
}

fn part_1(input: &str) -> String {
    let (mut computer, program) = parse(input);
    execute_program(&mut computer, &program);
    format_output(&computer.out)
}

fn part_2(input: &str) -> u64 {
    let (computer, program) = parse(input);
    let Some(lowest_a) = lowest_a(&computer, &program, 0) else {
        eprintln!("could not find solution to part 2");
        std::process::exit(1);
    };
    lowest_a
}
