fn main() {
    aoc::run(
        env!("CARGO_MANIFEST_DIR"),
        env!("CARGO_BIN_NAME"),
        part_1,
        part_2,
    );
}

fn parse(input: &str) -> Vec<Vec<u8>> {
    input.lines().map(|line| line.as_bytes().to_vec()).collect()
}

type Pos = (usize, usize);
type Step = (isize, isize);

#[derive(Debug, Default)]
struct Region {
    area: u32,
    perimeter: u32,
    sides: u32, // counted via corners and corners == sides
}

impl Region {
    fn price(&self) -> u64 {
        u64::from(self.area) * u64::from(self.perimeter)
    }
    fn bulk_price(&self) -> u64 {
        u64::from(self.area) * u64::from(self.sides)
    }
}

// corner check depends on this order (up, left, down, right)
const STEPS: [Step; 4] = [(-1, 0), (0, -1), (1, 0), (0, 1)];

fn plant_at(map: &[Vec<u8>], pos: Pos) -> Option<u8> {
    let (r, c) = pos;
    let row = map.get(r)?;
    row.get(c).copied()
}

fn neighbor(pos: Pos, step: Step) -> Option<Pos> {
    let (r, c) = pos;
    let (dr, dc) = step;
    let r = r.checked_add_signed(dr)?;
    let c = c.checked_add_signed(dc)?;
    Some((r, c))
}

fn count_corners(map: &[Vec<u8>], pos: Pos, plant: u8) -> u32 {
    u32::try_from(
        STEPS
            .iter()
            .zip(STEPS.iter().cycle().skip(1))
            .map(|(&current, &next)| {
                let (dr1, dc1) = current;
                let (dr2, dc2) = next;
                let diagonal = (dr1 + dr2, dc1 + dc2);

                let neighbor1 = same_plant_neighbor(map, pos, current, plant);
                let neighbor2 = same_plant_neighbor(map, pos, next, plant);
                let neighbor_diagonal = same_plant_neighbor(map, pos, diagonal, plant);

                (neighbor1, neighbor2, neighbor_diagonal)
            })
            .filter(|triple| matches!(triple, (None, None, _) | (Some(_), Some(_), None)))
            .count(),
    )
    .expect("there are at most 4 corners")
}

fn same_plant_neighbor(map: &[Vec<u8>], pos: Pos, step: Step, plant: u8) -> Option<Pos> {
    neighbor(pos, step).filter(|&n| plant_at(map, n) == Some(plant))
}

fn walk(
    map: &[Vec<u8>],
    current_pos: Pos,
    visited: &mut [Vec<bool>],
    current_plant: u8,
    region: &mut Region,
) {
    let (r, c) = current_pos;
    visited[r][c] = true;
    region.area += 1;
    region.sides += count_corners(map, current_pos, current_plant);
    for step in STEPS {
        let Some(next) = same_plant_neighbor(map, current_pos, step, current_plant) else {
            region.perimeter += 1;
            continue;
        };
        let (nr, nc) = next;
        if visited[nr][nc] {
            continue;
        }
        walk(map, next, visited, current_plant, region);
    }
}

fn find_regions(map: &[Vec<u8>]) -> Vec<Region> {
    let mut visited = vec![vec![false; map[0].len()]; map.len()];
    let mut regions = Vec::new();
    for (r, row) in map.iter().enumerate() {
        for (c, &plant) in row.iter().enumerate() {
            if visited[r][c] {
                continue;
            }
            let mut region = Region::default();
            walk(map, (r, c), &mut visited, plant, &mut region);
            regions.push(region);
        }
    }
    regions
}

fn total_price(regions: &[Region], pricing: fn(&Region) -> u64) -> u64 {
    regions.iter().map(pricing).sum()
}

fn part_1(input: &str) -> u64 {
    let map = parse(input);
    let regions = find_regions(&map);
    total_price(&regions, Region::price)
}

fn part_2(input: &str) -> u64 {
    let map = parse(input);
    let regions = find_regions(&map);
    total_price(&regions, Region::bulk_price)
}
