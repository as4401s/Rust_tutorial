// Lesson 10: Speed, dot products and matrix multiplication
//
// What it does: multiplies two 256 by 256 matrices with three plain loops, the core step of every neural network,
// and prints how long it took. Run it in debug and in release mode to see why `--release` matters.
// What it needs: Rust (rustup). The Python twin (matmul_python.py) needs Python 3 and, for the last line, NumPy.
// How to run:    cargo run -p lesson-10-speed-dot-matmul             (debug build, slow)
//                cargo run --release -p lesson-10-speed-dot-matmul   (release build, fast)
// What to expect: the matrix size, the checksum (the same in Python) and the time in milliseconds.

use std::time::Instant;

/// Dot product: multiply matching numbers of two lists and add the results.
fn dot(a: &[f32], b: &[f32]) -> f32 {
    let mut total = 0.0;
    for i in 0..a.len() {
        total += a[i] * b[i];
    }
    total
}

/// Builds an n by n matrix stored as one flat list (row after row) with simple repeatable numbers.
fn make_matrix(n: usize, seed: usize) -> Vec<f32> {
    (0..n * n).map(|i| ((i * seed) % 7) as f32 * 0.5).collect()
}

/// Multiplies two n by n matrices. Entry (row, col) of the result is the dot product of a row of `a` and a column of `b`.
fn matmul(a: &[f32], b: &[f32], n: usize) -> Vec<f32> {
    let mut result = vec![0.0f32; n * n];
    for row in 0..n {
        for col in 0..n {
            let mut total = 0.0;
            for k in 0..n {
                total += a[row * n + k] * b[k * n + col];
            }
            result[row * n + col] = total;
        }
    }
    result
}

fn main() {
    println!("dot([1, 2, 3], [4, 5, 6]) = {}", dot(&[1.0, 2.0, 3.0], &[4.0, 5.0, 6.0]));

    let n = 256;
    let a = make_matrix(n, 3);
    let b = make_matrix(n, 5);

    let start = Instant::now(); // start the stopwatch
    let c = matmul(&a, &b, n);
    let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;

    // add the results in f64 so the checksum stays exact (a long f32 sum would round)
    let checksum: f64 = c.iter().map(|&value| value as f64).sum();
    println!("matrix size: {n} x {n}");
    println!("checksum: {checksum}");
    println!("time: {elapsed_ms:.1} ms");
}
