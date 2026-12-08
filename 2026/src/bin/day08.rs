fn main() {
    aoc::run(
        env!("CARGO_MANIFEST_DIR"),
        env!("CARGO_BIN_NAME"),
        part_1,
        part_2,
    );
}

const ACTUAL_START_OFFSET: u64 = 100000000000000;

struct PasswordGenerator {
    seed: Vec<u8>,
    start: u64,
    length: u64,
}

impl PasswordGenerator {
    fn generate(&self) -> String {
        let stop = self.start + self.length;
        (self.start..stop)
            .map(|i| char::from(self.letter_at(i)))
            .collect()
    }

    fn letter_at(&self, mut position: u64) -> u8 {
        let seed_len = u64::try_from(self.seed.len())
            .expect("seed should not have a length wider than u64::MAX");
        while position >= seed_len {
            // position = L + k(k-1)/2
            // where k is the step number, and L == seed_len
            // quadratic formula with -b + sqrt(b^2-4ac) branch only

            // div_ceil(2) stands in for (1+root)/2
            let k = (1 + 8 * (position - seed_len)).isqrt().div_ceil(2);

            // for each step, its source + its destination are constant
            // within that step
            // first_source = 2(k-1)
            // block_start = L + k(k-1)/2
            // c = L + k(k-1)/2 + 2(k-1) = first_source + block_start
            // source_idx = c - position

            let first_source = 2 * (k - 1);
            let block_start = seed_len + (k * (k - 1)) / 2;
            let c = first_source + block_start;
            position = c - position;
        }
        let letter_idx =
            usize::try_from(position).expect("position should be below the seed length");
        self.seed[letter_idx]
    }
}

fn parse(input: &str) -> PasswordGenerator {
    let lines: Vec<&str> = input.lines().collect();
    let [seed, start, length] = lines[..] else {
        panic!("expected input with exactly three lines")
    };
    let seed: Vec<u8> = seed
        .strip_prefix("Seed: ")
        .expect("the first line of the input should be the seed line")
        .bytes()
        .collect();

    let start = start
        .strip_prefix("Password start: ")
        .expect("the second line of the input should be the password start line")
        .parse::<u64>()
        .expect("The start index of the password should be parseable into u64")
        - 1; // turn the start index into a zero-based index

    let length: u64 = length
        .strip_prefix("Password length: ")
        .expect("the third line of the input should be the password length line")
        .parse()
        .expect("The length of the password should be parseable into u64");

    PasswordGenerator {
        seed,
        start,
        length,
    }
}

fn part_1(input: &str) -> String {
    let generator = parse(input);
    generator.generate()
}

fn part_2(input: &str) -> String {
    let mut generator = parse(input);
    generator.start += ACTUAL_START_OFFSET;
    generator.generate()
}
