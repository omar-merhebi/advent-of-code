# Advent of Code

Solutions to [Advent of Code](https://adventofcode.com/) puzzles in Rust. Reusable code is placed in a shared helper crate, `aoc/`. Solutions for 2024 days 1–19 predate the crate's grid, parsing, and math helpers and use the crate only for input loading, CLI flags, and timing.

## Progress

<!-- progress:start -->

| Year | Progress | Days |
|------|----------|------|
| 2026 | `█████████████████████████` | 12/12 |
| 2024 | `████████████████████░░░░░` | 20/25 |

<!-- progress:end -->

The table above is generated on each commit by `update_progress.py` (Python 3.12 or later) via the pre-commit hook in `.githooks/`. To enable the hook in a new clone, run:

```sh
git config core.hooksPath .githooks
```

## Layout
```
aoc/            shared helper crate: input loading, CLI flags, timing, grids, parsing, math
2024/           package aoc2024, one binary per day in src/bin/day<NN>.rs
2026/           package aoc2026
template.rs     starting file for a new day
new_day.py      creates a day's source file and empty input files
```

## Running a day

Requires Rust 1.85 or later. Example for running 2024 day 1's puzzle:

```sh
cargo run --release -p aoc2024 --bin day01          # runs on real puzzle input for both parts
cargo run --release -p aoc2024 --bin day01 -- -e    # runs the example input for both parts
cargo run --release -p aoc2024 --bin day01 -- -e 2  # runs the second example for both parts (named day01_example2.txt)
cargo run --release -p aoc2024 --bin day01 -- -p 2  # runs the real input for part 2 only
cargo run --release -p aoc2024 --bin day01 --features aoc/count-memory  # prints each part's peak heap memory
```

Each run prints the solution and the execution time for each part.

## Puzzle inputs

Advent of Code asks that puzzle inputs and puzzle text not be published. `new_day.py` creates an `inputs/` directory which is gitignored. To run a day, save your input as `inputs/<year>/day<NN>.txt` and examples as `inputs/<year>/day<NN>_example.txt`, `day<NN>_example2.txt`, and so on.

## Starting a new day

To create a new day (requires Python 3.6 or later):

```sh
python3 new_day.py <year> <day>
```

This copies `template.rs` to `<year>/src/bin/day<NN>.rs`, creates the year's Cargo package if it does not exist, and creates the following input files:

```
inputs/<year>/day<NN>.txt
inputs/<year>/day<NN>_example.txt
```

Note: if the day's source file already exists, `new_day.py` stops with an error and does not create or overwrite any files.
