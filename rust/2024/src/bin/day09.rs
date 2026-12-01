fn main() {
    aoc::run(
        env!("CARGO_MANIFEST_DIR"),
        env!("CARGO_BIN_NAME"),
        part_1,
        part_2,
    );
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct Segment {
    id: Option<u32>,
    start: usize,
    size: usize,
}

fn parse(input: &str) -> (Vec<Segment>, usize) {
    let mut pos: usize = 0;
    let segments: Vec<Segment> = input
        .trim()
        .chars()
        .enumerate()
        .map(|(idx, ch)| {
            let Some(block_size) = ch.to_digit(10) else {
                eprintln!("could not parse {ch} into u32");
                std::process::exit(1);
            };
            let size = usize::try_from(block_size).expect("max block size is 9");
            let id = if idx % 2 == 0 {
                Some(u32::try_from(idx / 2).expect("file id should fit in u32"))
            } else {
                None
            };
            let start = pos;
            pos += size;
            Segment { id, start, size }
        })
        .collect();
    (segments, pos)
}

fn expand(segments: &[Segment], disk_size: usize) -> Vec<Option<u32>> {
    let mut expanded = vec![None; disk_size];
    for segment in segments {
        expanded[segment.start..segment.start + segment.size].fill(segment.id);
    }
    expanded
}

#[allow(dead_code)]
fn render(diskmap: &[Option<u32>]) -> String {
    diskmap
        .iter()
        .map(|&id| match id {
            Some(n) => n.to_string(),
            None => ".".to_string(),
        })
        .collect()
}

fn compact_fragmented(diskmap: &mut [Option<u32>]) {
    // Assumes the input has at least one digit. Safe for AoC.
    let mut right = diskmap.len() - 1;
    let mut left = 0;
    while left < right {
        let val_left = diskmap[left];
        let val_right = diskmap[right];

        match (val_left, val_right) {
            (_, None) => right -= 1,
            (None, Some(_)) => diskmap.swap(left, right),
            (Some(_), _) => left += 1,
        };
    }
}

fn compact_whole(segments: &mut [Segment]) {
    let mut right = segments.len();
    while right > 0 {
        right -= 1;
        let segment = segments[right];
        if segment.id.is_none() {
            continue;
        }

        let Some(span) = segments
            .iter_mut()
            .take_while(|seg| seg.start < segment.start)
            .find(|seg| seg.size >= segment.size && seg.id.is_none())
        else {
            continue;
        };
        let remaining = span.size - segment.size;
        let old_start = span.start;
        let new_start = span.start + segment.size;
        *span = Segment {
            size: remaining,
            start: new_start,
            ..*span
        };
        segments[right] = Segment {
            start: old_start,
            ..segment
        };
    }
}

fn checksum(diskmap: &[Option<u32>]) -> u64 {
    diskmap
        .iter()
        .enumerate()
        .filter_map(|(pos, &block)| {
            let pos = u64::try_from(pos).expect("block positions fit in u64");
            block.map(|b| u64::from(b) * pos)
        })
        .sum()
}

fn part_1(input: &str) -> u64 {
    let (segments, disk_size) = parse(input);
    let mut diskmap = expand(&segments, disk_size);
    compact_fragmented(&mut diskmap);
    checksum(&diskmap)
}

fn part_2(input: &str) -> u64 {
    let (mut segments, disk_size) = parse(input);
    compact_whole(&mut segments);
    let diskmap = expand(&segments, disk_size);
    checksum(&diskmap)
}
