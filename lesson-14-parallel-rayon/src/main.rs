// Lesson 14: Using every CPU core with Rayon
//
// What it does: computes the sum of squares of 50 million numbers one core at a time, then on all cores at once
// with the Rayon library, and scales the same list in place both ways. Rayon turns `.iter()` into `.par_iter()`.
// What it needs: Rust (rustup). Rayon is downloaded by cargo the first time (see Cargo.toml).
// How to run:    cargo run --release -p lesson-14-parallel-rayon
// What to expect: the number of worker threads, two identical results and the time of each method.

use rayon::prelude::*;
use std::time::Instant;

fn main() {
    println!("rayon worker threads: {}", rayon::current_num_threads());

    // 50 million numbers 0, 1, 2 ... 99, 0, 1 ... stored as decimals. Every square and every partial sum is a whole
    // number below 2^53, so the order of the additions cannot change the result.
    let mut data: Vec<f64> = (0..50_000_000u64).map(|i| (i % 100) as f64).collect();

    // One core: an ordinary iterator.
    let start = Instant::now();
    let sequential: f64 = data.iter().map(|x| x * x).sum();
    let sequential_ms = start.elapsed().as_secs_f64() * 1000.0;

    // All cores: the same code with par_iter(). Rayon splits the list into pieces and shares them between threads.
    let start = Instant::now();
    let parallel: f64 = data.par_iter().map(|x| x * x).sum();
    let parallel_ms = start.elapsed().as_secs_f64() * 1000.0;

    println!("sum of squares, one core:  {sequential}  in {sequential_ms:.1} ms");
    println!("sum of squares, all cores: {parallel}  in {parallel_ms:.1} ms");
    println!("same result: {}", sequential == parallel);
    println!("speed-up: {:.1}x", sequential_ms / parallel_ms);

    // Changing every value in place: par_iter_mut() gives each thread its own separate pieces to change.
    let start = Instant::now();
    data.par_iter_mut().for_each(|x| *x = *x / 99.0);
    let scale_ms = start.elapsed().as_secs_f64() * 1000.0;
    println!("scaled 50 million values into the range 0 to 1 in {scale_ms:.1} ms, last value {}", data[49_999_999]);
}
