"""Update README progress bars via a commit hook."""

import subprocess
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).parent.resolve()
README = ROOT / "README.md"

BAR_WIDTH = 25


def git(*args: str) -> str:
    result = subprocess.run(
        ["git", *args], capture_output=True, cwd=ROOT, text=True, check=True
    )
    return result.stdout


def solved_days() -> Counter[int]:
    """Count the number of solved days per year.

    A day is considered solved when its source file is tracked or staged and the
    staged copy does not contain `todo!()`.
    """
    day_files = git("ls-files", "*/src/bin/day*.rs").splitlines()
    return Counter(
        int(Path(path).parts[0])
        for path in day_files
        if "todo!()" not in git("show", f":{path}")
    )


def total_days(year: int) -> int:
    """Return the number of puzzles in a year.

    Pre-2025, Advent of Code had 25 days. Years 2025 and later have 12 days.
    """
    if year < 2025:
        return 25
    return 12


def progress_bar(count: int, total: int) -> str:
    """Return a progress bar of width `BAR_WIDTH` filled in proportion to `count` out of `total`."""
    filled = count * BAR_WIDTH // total
    unfilled = BAR_WIDTH - filled
    return f"{'█' * filled}{'░' * unfilled}"


def progress_table(solved: Counter[int]) -> str:
    """Build the progress table, newest year first."""
    table = ["| Year | Progress | Days |", "|------|----------|------|"]
    for year, count in sorted(solved.items(), reverse=True):
        total = total_days(year)
        row = [
            f" {year} ",
            f" `{progress_bar(count, total)}` ",
            f" {count}/{total} ",
        ]
        table.append(f"|{'|'.join(row)}|")

    return "\n".join(table)


def write_progress(table: str) -> None:
    """Replace the README's progress table with `table`."""
    readme = README.read_text(encoding="utf-8")
    sep_start = "<!-- progress:start -->"
    sep_end = "<!-- progress:end -->"

    before, found_start, after_start = readme.partition(sep_start)
    _, found_end, rest = after_start.partition(sep_end)

    if not found_start or not found_end:
        raise SystemExit(
            "README.md progress markers are missing or out of order. Expected:\n"
            f"\n{sep_start}\n...\n{sep_end}"
        )

    readme = before + sep_start + "\n\n" + table + "\n\n" + sep_end + rest

    README.write_text(readme, encoding="utf-8")


def main() -> None:
    solved = solved_days()
    table = progress_table(solved)
    write_progress(table)
    git("add", "README.md")


if __name__ == "__main__":
    main()
