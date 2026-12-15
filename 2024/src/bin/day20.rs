use aoc::grid::{Grid, Offset, Position, find_byte};

fn main() {
    aoc::run(
        env!("CARGO_MANIFEST_DIR"),
        env!("CARGO_BIN_NAME"),
        part_1,
        part_2,
    );
}

struct RaceTrack {
    track: Grid<bool>,
    picoseconds: Grid<Option<usize>>,
    start: Position,
    end: Position,
}

impl RaceTrack {
    fn parse(input: &str) -> Self {
        let track = Grid::parse_bool(input, b".SE", b"#");
        let start = find_byte(input, b'S').expect("an 'S' byte should exist in the input");
        let end = find_byte(input, b'E').expect("an 'E' byte should exist in the input");
        let picoseconds = Self::compute_picoseconds(&track, start);

        Self {
            track,
            picoseconds,
            start,
            end,
        }
    }

    fn compute_picoseconds(track: &Grid<bool>, start: Position) -> Grid<Option<usize>> {
        let mut picoseconds = track.full_like(None);

        let mut next: Option<Position> = Some(start);
        let mut distance = 0_usize;
        while let Some(position) = next {
            picoseconds[position] = Some(distance);
            next = track.neighbors4(position).find_map(|(pos, &is_track)| {
                (is_track && picoseconds[pos].is_none()).then_some(pos)
            });
            distance += 1;
        }
        picoseconds
    }

    #[allow(dead_code)]
    fn track_view(&self) -> Grid<char> {
        let mut track = self.track.map(|&is_track| if is_track { '.' } else { '#' });
        track[self.start] = 'S';
        track[self.end] = 'E';
        track
    }

    #[allow(dead_code)]
    fn picoseconds_view(&self) -> Grid<String> {
        self.picoseconds
            .map(|&cell| cell.map_or_else(|| String::from("."), |distance| distance.to_string()))
    }

    fn cheat_savings(&self, max_cheat: usize) -> Vec<usize> {
        // returns a vec indexed by picoseconds saved,
        // with value being number of cheats that save that many picoseconds
        let max_pico =
            self.picoseconds[self.end].expect("the end position should be on the picoseconds grid");

        let offsets: Vec<Offset> = Offset::l1_ball(max_cheat).collect();

        let mut savings = vec![0; max_pico + 1];
        for (position, distance) in self
            .picoseconds
            .iter()
            .filter_map(|(pos, &cell)| cell.map(|distance| (pos, distance)))
        {
            let picoseconds_saved = offsets.iter().filter_map(|&offset| {
                let (_, &target) = self.picoseconds.get_relative(position, offset)?;
                let target = target?;
                let manhattan = offset.manhattan_length();
                (target > distance + manhattan).then(|| target - distance - manhattan)
            });
            for idx in picoseconds_saved {
                savings[idx] += 1;
            }
        }
        savings
    }
}

fn part_1(input: &str) -> usize {
    let racetrack = RaceTrack::parse(input);
    let savings = racetrack.cheat_savings(2);
    savings.iter().skip(100).sum()
}

fn part_2(input: &str) -> usize {
    let racetrack = RaceTrack::parse(input);
    let savings = racetrack.cheat_savings(20);
    savings.iter().skip(100).sum()
}
