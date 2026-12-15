pub mod grid;
pub mod math;
pub mod parse;

#[cfg(feature = "count-memory")]
mod memory;

use clap::Parser;
use std::fmt::Display;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

#[cfg(feature = "count-memory")]
use crate::memory::{peak, reset_peak};

static IS_EXAMPLE: OnceLock<bool> = OnceLock::new();

#[derive(Parser, Debug)]
struct Args {
    #[arg(short, long, num_args=0..=1, default_missing_value="1")]
    example: Option<u32>,

    #[arg(short, long, value_parser=clap::value_parser!(u32).range(1..=2))]
    part: Option<u32>,
}

fn input_path(package_dir: &str, day: &str, example: Option<u32>) -> PathBuf {
    let path = Path::new(package_dir);

    // Cargo should always pass the year's package dir.
    let year = path
        .file_name()
        .expect("package_dir should end in the year's dir name")
        .to_str()
        .expect("directory name should be valid UTF-8");

    let repo_root = path.parent().expect("package_dir should have a parent");

    let fname = match example {
        None => format!("{day}.txt"),
        Some(1) => format!("{day}_example.txt"),
        Some(n) => format!("{day}_example{n}.txt"),
    };

    repo_root.join("inputs").join(year).join(fname)
}

pub fn run<A: Display, B: Display>(
    package_dir: &str,
    day: &str,
    part_1: fn(&str) -> A,
    part_2: fn(&str) -> B,
) {
    let args = Args::parse();
    IS_EXAMPLE
        .set(args.example.is_some())
        .expect("run was called twice");
    let path = input_path(package_dir, day, args.example);
    let input_text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("Unable to read file: {} {e}", path.display());
            std::process::exit(1);
        }
    };

    if input_text.is_empty() {
        eprintln!("Input text in file {} is empty!", path.display());
        std::process::exit(1);
    }

    if args.part.is_none() || args.part == Some(1) {
        run_part(1, &input_text, part_1);
    }

    if args.part.is_none() || args.part == Some(2) {
        run_part(2, &input_text, part_2);
    }
}

fn run_part<T: Display>(part: u32, input_text: &str, part_fn: fn(&str) -> T) {
    #[cfg(feature = "count-memory")]
    let start_mem = reset_peak();

    let start = std::time::Instant::now();
    let answer = part_fn(input_text);
    let duration = start.elapsed();

    #[cfg(feature = "count-memory")]
    let bytes = (peak() - start_mem) as f64;

    println!(
        "\nPart {part}: {answer}\nExecution time: {:.2} ms",
        duration.as_secs_f64() * 1000.0
    );

    #[cfg(feature = "count-memory")]
    println!("Peak memory: {:.2} MiB", bytes / (1024.0 * 1024.0));
}

#[inline]
pub fn is_example() -> bool {
    IS_EXAMPLE
        .get()
        .copied()
        .expect("run must be called first before checking if the input is for an example.")
}
