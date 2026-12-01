//! Generates the puzzle sets of the board sizes given into `puzzle_sets/`. Of a size's first seeds
//! it keeps the puzzles generated fastest: some take minutes, so each is generated in a process of
//! its own, stopped once it has taken longer than any kept puzzle may.
//!
//! `cargo run --release -p neti_nori_puzzle_rules --features puzzle_set_generation --bin generate_puzzle_sets -- 4 5 6`
//! `... -- --longest-seconds 600 --seeds-tried 2000 15 16`

use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::time::{Duration, Instant};

use neti_nori_puzzle_rules::{Puzzle, decode_puzzle_set, encode_puzzle_set};

/// Asks this program for the one puzzle of a size and a seed, written to its output as a set.
const GENERATE_ONE_PUZZLE_ARGUMENT: &str = "--generate-one-puzzle";
const PUZZLE_SETS_FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/puzzle_sets");
const GENERATION_POLL_INTERVAL: Duration = Duration::from_millis(5);

#[derive(Clone, Copy)]
struct GenerationSettings {
    /// Seeds tried, counting from zero.
    seeds_tried: u64,
    puzzles_kept: usize,
    longest_generation_time: Duration,
}

/// The puzzle of a size and seed, generated in a process of its own, with the time it took; none
/// when it takes too long.
fn generate_in_own_process(
    size: usize,
    seed: u64,
    longest_generation_time: Duration,
) -> Option<(Duration, Puzzle)> {
    let program = std::env::current_exe().expect("this program has a path");
    let arguments = [
        GENERATE_ONE_PUZZLE_ARGUMENT.to_owned(),
        size.to_string(),
        seed.to_string(),
    ];
    let start = Instant::now();
    let mut process = Command::new(program)
        .args(arguments)
        .stdout(Stdio::piped())
        .spawn()
        .expect("this program starts");
    while start.elapsed() < longest_generation_time {
        if let Some(status) = process
            .try_wait()
            .expect("a started program can be waited for")
        {
            let mut bytes = Vec::new();
            process.stdout.take()?.read_to_end(&mut bytes).ok()?;
            let (_, mut puzzles) = decode_puzzle_set(&bytes).filter(|_| status.success())?;
            return Some((start.elapsed(), puzzles.pop()?));
        }
        std::thread::sleep(GENERATION_POLL_INTERVAL);
    }
    process.kill().expect("a started program can be stopped");
    process.wait().expect("a stopped program ends");
    None
}

/// Takes the next seed until all are tried, and sends each puzzle generated in time.
fn generate_seeds_in_turn(
    size: usize,
    settings: GenerationSettings,
    next_seed: &AtomicU64,
    puzzle_sender: &Sender<(Duration, Puzzle)>,
) {
    loop {
        let seed = next_seed.fetch_add(1, Ordering::Relaxed);
        if seed >= settings.seeds_tried {
            return;
        }
        if let Some(timed_puzzle) =
            generate_in_own_process(size, seed, settings.longest_generation_time)
        {
            puzzle_sender
                .send(timed_puzzle)
                .expect("the set waits for every puzzle");
        }
    }
}

/// The size's puzzles generated fastest, as many as are kept, in seed order.
fn fastest_puzzles_of_size(size: usize, settings: GenerationSettings) -> Vec<Puzzle> {
    let worker_count = std::thread::available_parallelism()
        .map_or(1, |threads| threads.get() / 2)
        .max(1);
    let next_seed = AtomicU64::new(0);
    let (puzzle_sender, puzzle_receiver) = channel();
    std::thread::scope(|scope| {
        for _ in 0..worker_count {
            let (next_seed, puzzle_sender) = (&next_seed, puzzle_sender.clone());
            scope.spawn(move || generate_seeds_in_turn(size, settings, next_seed, &puzzle_sender));
        }
    });
    drop(puzzle_sender);
    let mut timed: Vec<(Duration, Puzzle)> = puzzle_receiver.iter().collect();
    timed.sort_by_key(|(time, puzzle)| (*time, puzzle.seed));
    let slowest_kept = timed
        .get(settings.puzzles_kept.min(timed.len()).saturating_sub(1))
        .map(|(time, _)| *time);
    let mut kept: Vec<Puzzle> = timed
        .into_iter()
        .take(settings.puzzles_kept)
        .map(|(_, puzzle)| puzzle)
        .collect();
    kept.sort_by_key(|puzzle| puzzle.seed);
    println!(
        "{size}×{size}: kept {} of {} seeds, the slowest {slowest_kept:?}",
        kept.len(),
        settings.seeds_tried
    );
    kept
}

/// The sizes, and the settings from `--longest-seconds`, `--seeds-tried` and `--puzzles-kept`.
fn sizes_and_settings(arguments: &[String]) -> (Vec<usize>, GenerationSettings) {
    let mut settings = GenerationSettings {
        seeds_tried: 400,
        puzzles_kept: 100,
        longest_generation_time: Duration::from_secs(8),
    };
    let mut sizes = Vec::new();
    let mut remaining = arguments.iter();
    while let Some(argument) = remaining.next() {
        let mut number = || {
            remaining
                .next()
                .and_then(|value| value.parse::<u64>().ok())
                .expect("an option takes a number")
        };
        match argument.as_str() {
            "--longest-seconds" => settings.longest_generation_time = Duration::from_secs(number()),
            "--seeds-tried" => settings.seeds_tried = number(),
            "--puzzles-kept" => settings.puzzles_kept = number() as usize,
            size => sizes.push(size.parse().expect("sizes are numbers")),
        }
    }
    (sizes, settings)
}

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    if let Some((first, rest)) = arguments.split_first()
        && first == GENERATE_ONE_PUZZLE_ARGUMENT
    {
        let [size, seed] = rest else {
            panic!("{GENERATE_ONE_PUZZLE_ARGUMENT} takes a size and a seed")
        };
        let size: usize = size.parse().expect("a size is a number");
        let puzzle = Puzzle::generate(size, seed.parse().expect("a seed is a number"));
        std::io::stdout()
            .write_all(&encode_puzzle_set(size, &[puzzle]))
            .expect("the puzzle can be written");
        return;
    }
    let (sizes, settings) = sizes_and_settings(&arguments);
    for size in sizes {
        let set = fastest_puzzles_of_size(size, settings);
        if !set.is_empty() {
            let path = format!("{PUZZLE_SETS_FOLDER}/size_{size}.puzzles");
            std::fs::write(path, encode_puzzle_set(size, &set)).expect("the set can be written");
        }
    }
}
