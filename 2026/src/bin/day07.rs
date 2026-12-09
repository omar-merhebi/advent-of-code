use aoc::grid::{Offset, Position};
use itertools::Itertools;
use nalgebra::DMatrix;
use std::collections::{HashMap, HashSet};

fn main() {
    aoc::run(
        env!("CARGO_MANIFEST_DIR"),
        env!("CARGO_BIN_NAME"),
        part_1,
        part_2,
    );
}

#[derive(Debug)]
enum Instruction {
    At { position: Position },
    Offset { offset: Offset, from: String },
    Between { a: String, b: String },
}

impl Instruction {
    fn references(&self) -> Vec<&str> {
        match self {
            Self::At { .. } => vec![],
            Self::Offset { offset: _, from } => vec![from.as_str()],
            Self::Between { a, b } => vec![a.as_str(), b.as_str()],
        }
    }
}

fn parse(input: &str) -> HashMap<String, Vec<Instruction>> {
    input
        .lines()
        .map(|line| {
            if let Some((sequence, coords)) = line.split_once(" is at ") {
                let (row, col) = coords
                    .split(',')
                    .map(|x| {
                        x.parse::<usize>()
                            .expect("the coordinates should parse into usize")
                    })
                    .collect_tuple()
                    .expect("there should only be one coordinate pair on an 'is at' line");
                (
                    sequence.to_string(),
                    Instruction::At {
                        position: Position { row, col },
                    },
                )
            } else if let Some((sequence, after)) = line.split_once(" is between ") {
                let (a, b) = after
                    .split(" and ")
                    .map(|x| x.to_string())
                    .collect_tuple()
                    .expect("a between line should have one 'and' between two sequences");
                (sequence.to_string(), Instruction::Between { a, b })
            } else if let Some((sequence, after)) = line.split_once(" is ") {
                let (offset, from) = after.split(" from ").collect_tuple().expect(
                    "a 'from' line should have one 'from' between a coordinate and a sequence",
                );
                let (row, col) = offset
                    .split(',')
                    .map(|x| {
                        x.parse::<isize>()
                            .expect("the coordinates should parse into isize")
                    })
                    .collect_tuple()
                    .expect("there should only be one coordinate pair on a 'from' line");
                (
                    sequence.to_string(),
                    Instruction::Offset {
                        offset: Offset { row, col },
                        from: from.to_string(),
                    },
                )
            } else {
                panic!("unrecognized line {line}");
            }
        })
        .into_group_map()
}

struct Resolver<'a> {
    instructions: &'a HashMap<String, Vec<Instruction>>,
    resolved: HashMap<String, Position>,
    in_progress: HashSet<String>,
}

impl<'a> Resolver<'a> {
    fn new(instructions: &'a HashMap<String, Vec<Instruction>>) -> Self {
        Self {
            instructions,
            resolved: HashMap::new(),
            in_progress: HashSet::new(),
        }
    }

    fn resolve(&mut self, sequence: &str) -> Option<Position> {
        if let Some(&coords) = self.resolved.get(sequence) {
            return Some(coords);
        }

        let instructions = self.instructions;
        let seq_instructions = instructions.get(sequence)?;

        // cycle guard, if we are currently trying to resolve the current sequence already
        // return None
        let is_cycle = !self.in_progress.insert(sequence.to_string());
        if is_cycle {
            return None;
        }

        let resolved_pos = seq_instructions
            .iter()
            .find_map(|instruction| self.resolve_instruction(instruction));
        self.in_progress.remove(sequence);
        if let Some(position) = resolved_pos {
            self.resolved.insert(sequence.to_string(), position);
        }
        resolved_pos
    }

    fn resolve_instruction(&mut self, instruction: &Instruction) -> Option<Position> {
        let result = match instruction {
            Instruction::At { position } => *position,
            Instruction::Offset { offset, from } => {
                let pos = self.resolve(from)?;
                pos.step(*offset).expect(
                "the offsets found in the input should not result in negative coordinate values",
            )
            }
            Instruction::Between { a, b } => {
                let pos_a = self.resolve(a)?;
                let pos_b = self.resolve(b)?;
                let offset = pos_a.offset_to(pos_b);

                pos_a
                .step(offset / 2)
                .expect("a midpoint between two valid coordinates should not result in negative coordinate values")
            }
        };
        Some(result)
    }
}

fn find_sequence(
    sequence: &str,
    instructions: &HashMap<String, Vec<Instruction>>,
) -> Option<Position> {
    let mut resolver = Resolver::new(instructions);
    resolver.resolve(sequence)
}

fn render_position(position: Position) -> String {
    format!("{},{}", position.row, position.col)
}

fn name_indices(instructions: &HashMap<String, Vec<Instruction>>) -> HashMap<&str, usize> {
    let defined = instructions.keys().map(String::as_str);
    let referenced = instructions
        .values()
        .flatten()
        .flat_map(Instruction::references);
    defined
        .chain(referenced)
        .unique()
        .enumerate()
        .map(|(s, seq)| (seq, s))
        .collect()
}

fn build_system(
    instructions: &HashMap<String, Vec<Instruction>>,
    indices: &HashMap<&str, usize>,
) -> (DMatrix<f64>, DMatrix<f64>) {
    let rows: usize = instructions.values().map(Vec::len).sum();
    let cols = indices.len();
    let mut amat = DMatrix::<f64>::zeros(rows, cols);
    let mut bmat = DMatrix::<f64>::zeros(rows, 2);

    for (row, (subject, instruction)) in instructions
        .iter()
        .flat_map(|(s, ins)| ins.iter().map(move |i| (s, i)))
        .enumerate()
    {
        let subject_col = indices[subject.as_str()];
        match instruction {
            Instruction::At { position } => {
                amat[(row, subject_col)] = 1.0;
                bmat[(row, 0)] = position.row as f64;
                bmat[(row, 1)] = position.col as f64;
            }
            Instruction::Offset { offset, from } => {
                let col_from = indices[from.as_str()];

                amat[(row, subject_col)] = 1.0;
                amat[(row, col_from)] = -1.0;
                bmat[(row, 0)] = offset.row as f64;
                bmat[(row, 1)] = offset.col as f64;
            }
            Instruction::Between { a, b } => {
                let col_a = indices[a.as_str()];
                let col_b = indices[b.as_str()];

                amat[(row, subject_col)] = 2.0;
                amat[(row, col_a)] = -1.0;
                amat[(row, col_b)] = -1.0;
            }
        }
    }
    (amat, bmat)
}

fn solve_position(
    instructions: &HashMap<String, Vec<Instruction>>,
    target: &str,
) -> Option<Position> {
    let indices = name_indices(instructions);
    let (amat, bmat) = build_system(instructions, &indices);

    let amat_decomp = amat.svd(true, true);
    let solution = amat_decomp
        .solve(&bmat, 1e-9)
        .expect("the U and V should not be missing");
    let target_row = indices.get(target).copied()?;

    Some(Position {
        row: solution[(target_row, 0)].round() as usize,
        col: solution[(target_row, 1)].round() as usize,
    })
}

fn part_1(input: &str) -> String {
    let instructions = parse(input);
    let shovel =
        find_sequence("SHOVEL", &instructions).expect("SHOVEL should be defined in the input");

    render_position(shovel)
}

fn part_2(input: &str) -> String {
    let instructions = parse(input);
    let x = solve_position(&instructions, "X").expect("the solve should give a position for X");
    render_position(x)
}
