use std::collections::{HashMap, HashSet};

fn main() {
    aoc::run(
        env!("CARGO_MANIFEST_DIR"),
        env!("CARGO_BIN_NAME"),
        part_1,
        part_2,
    );
}

type Pos = (isize, isize);

struct AntennaMap {
    antennas: HashMap<u8, Vec<Pos>>,
    rows: isize,
    cols: isize,
}

impl AntennaMap {
    fn contains(&self, pos: Pos) -> bool {
        let (r, c) = pos;
        (0..self.rows).contains(&r) && (0..self.cols).contains(&c)
    }
}

fn parse(input: &str) -> AntennaMap {
    let mut antennas: HashMap<u8, Vec<Pos>> = HashMap::new();
    let rows =
        isize::try_from(input.lines().count()).expect("input length is bounded by isize::MAX");

    let Some(first_line) = input.lines().next() else {
        eprintln!("could not get the first line of the input");
        std::process::exit(1);
    };
    let cols = isize::try_from(first_line.len()).expect("input length is bounded by isize::MAX");

    for (r, line) in input.lines().enumerate() {
        let r = isize::try_from(r).expect("input length is bounded by isize::MAX");

        for (c, byte) in line.bytes().enumerate() {
            if byte == b'.' {
                continue;
            }
            let c = isize::try_from(c).expect("input length is bounded by isize::MAX");
            antennas.entry(byte).or_default().push((r, c));
        }
    }

    AntennaMap {
        antennas,
        rows,
        cols,
    }
}

fn delta(a: Pos, b: Pos) -> Pos {
    let (ar, ac) = a;
    let (br, bc) = b;
    (br - ar, bc - ac)
}

fn paired_antinodes(antenna_map: &AntennaMap, a: Pos, b: Pos) -> Vec<Pos> {
    let (dr, dc) = delta(a, b);
    [2, -1]
        .iter()
        .map(|&mult| {
            let (r, c) = a;
            (dr * mult + r, dc * mult + c)
        })
        .filter(|antinode| antenna_map.contains(*antinode))
        .collect()
}

fn harmonic_antinodes(antenna_map: &AntennaMap, a: Pos, b: Pos) -> Vec<Pos> {
    let (r, c) = a;
    let (dr, dc) = delta(a, b);
    (0..)
        .map(|step| (dr * step + r, dc * step + c))
        .take_while(|&pos| antenna_map.contains(pos))
        .chain(
            (0..)
                .map(|step| (dr * -step + r, dc * -step + c))
                .take_while(|&pos| antenna_map.contains(pos)),
        )
        .collect()
}

fn find_antinodes(
    antenna_map: &AntennaMap,
    model: fn(&AntennaMap, Pos, Pos) -> Vec<Pos>,
) -> HashSet<Pos> {
    let mut antinodes = HashSet::new();
    for antennas in antenna_map.antennas.values() {
        for (a, &antenna) in antennas.iter().enumerate() {
            let rest = &antennas[a + 1..];
            for &next in rest {
                antinodes.extend(model(antenna_map, antenna, next));
            }
        }
    }
    antinodes
}

fn part_1(input: &str) -> usize {
    let antenna_map = parse(input);
    let antinodes = find_antinodes(&antenna_map, paired_antinodes);
    antinodes.len()
}

fn part_2(input: &str) -> usize {
    let antenna_map = parse(input);
    let antinodes = find_antinodes(&antenna_map, harmonic_antinodes);
    antinodes.len()
}
