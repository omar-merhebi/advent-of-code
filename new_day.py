"""Start a new Advent of Code day in Rust.

Copies rust/template.rs to rust/YEAR/src/bin/dayNN.rs (creating the year's
Cargo package if needed), and creates empty inputs/YEAR/dayNN.txt and
inputs/YEAR/dayNN_example.txt to paste into.

Usage: uv run new_day.py YEAR DAY
"""
import argparse
import pathlib
import shutil
import subprocess

ROOT = pathlib.Path(__file__).parent.resolve()
RUST = ROOT / 'rust'
TEMPLATE = RUST / 'template.rs'


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument('year', type=int)
    parser.add_argument('day', type=int, choices=range(1, 26), metavar='day')
    args = parser.parse_args()
    day = f'day{args.day:02d}'

    script = RUST / str(args.year) / 'src' / 'bin' / f'{day}.rs'
    if script.exists():
        parser.error(f'{script} already exists')
    create_day(args.year, script)
    print(f'Created {script}')

    inputs = ROOT / 'inputs' / str(args.year)
    inputs.mkdir(parents=True, exist_ok=True)
    for name in (f'{day}.txt', f'{day}_example.txt'):
        input_path = inputs / name
        if not input_path.exists():
            input_path.touch()
            print(f'Created {input_path}')

    print(f'Run with: cd {RUST / str(args.year)} && cargo run --release --bin {day} -- -e')


def create_day(year: int, script: pathlib.Path):
    package = RUST / str(year)
    if (package / 'Cargo.toml').exists():
        script.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy(TEMPLATE, script)
        return

    # Every cargo command loads the whole workspace, and a package with no
    # program in it breaks that, so the day file replaces main.rs before
    # the helper dependency is added.
    subprocess.run(['cargo', 'new', '--name', f'aoc{year}', str(year)],
                   cwd=RUST, check=True)
    script.parent.mkdir()
    shutil.copy(TEMPLATE, script)
    (package / 'src' / 'main.rs').unlink()
    subprocess.run(['cargo', 'add', '-p', f'aoc{year}', '--path', 'aoc'],
                   cwd=RUST, check=True)
    # use the lint settings from the workspace's Cargo.toml (recent versions
    # of `cargo new` already add this; older ones don't)
    manifest = package / 'Cargo.toml'
    if '[lints]' not in manifest.read_text():
        with open(manifest, 'a') as f:
            f.write('\n[lints]\nworkspace = true\n')
    print(f'Created Cargo package {package}')


if __name__ == '__main__':
    main()
