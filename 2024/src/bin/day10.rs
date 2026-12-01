use std::collections::HashMap;

fn main() {
    aoc::run(
        env!("CARGO_MANIFEST_DIR"),
        env!("CARGO_BIN_NAME"),
        part_1,
        part_2,
    );
}

fn parse(input: &str) -> Vec<Vec<u32>> {
    input
        .lines()
        .map(|line| {
            line.chars()
                .map(|ch| {
                    ch.to_digit(10)
                        .expect("heights are 0-9 so they should fit in u32")
                })
                .collect()
        })
        .collect()
}

type Node = (usize, usize);
type Step = (isize, isize);

const STEPS: [Step; 4] = [(-1, 0), (0, -1), (1, 0), (0, 1)];

fn height_at(map: &[Vec<u32>], node: Node) -> Option<u32> {
    let (r, c) = node;
    let row = map.get(r)?;
    row.get(c).copied()
}

fn neighbor(node: Node, step: Step) -> Option<Node> {
    let (r, c) = node;
    let (dr, dc) = step;
    let r = r.checked_add_signed(dr)?;
    let c = c.checked_add_signed(dc)?;
    Some((r, c))
}

fn walk(map: &[Vec<u32>], paths: &mut HashMap<(Node, Node), u32>, start: Node, current: Node) {
    let Some(current_height) = height_at(map, current) else {
        eprintln!("could not get height value at {:?}", current);
        std::process::exit(1);
    };
    if current_height == 9 {
        *paths.entry((start, current)).or_default() += 1;
        return;
    }
    for step in STEPS {
        let Some(neighbor) = neighbor(current, step) else {
            continue;
        };
        let Some(height) = height_at(map, neighbor) else {
            continue;
        };
        if height != current_height + 1 {
            continue;
        }
        walk(map, paths, start, neighbor);
    }
}

fn find_paths(map: &[Vec<u32>]) -> HashMap<(Node, Node), u32> {
    let mut paths = HashMap::new();
    for (r, row) in map.iter().enumerate() {
        for (c, &col) in row.iter().enumerate() {
            if col != 0 {
                continue;
            }
            walk(map, &mut paths, (r, c), (r, c));
        }
    }
    paths
}

fn part_1(input: &str) -> usize {
    let map = parse(input);
    let paths = find_paths(&map);
    paths.keys().count()
}

fn part_2(input: &str) -> u32 {
    let map = parse(input);
    let paths = find_paths(&map);
    paths.values().sum()
}
