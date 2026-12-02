# Lesson 10: Speed, dot products and matrix multiplication

Matrix multiplication is the core step of every neural network. This lesson multiplies two 256 by 256 matrices with three plain loops and times it in Rust (debug and release builds), in plain Python and in NumPy.

## What you will learn

- A dot product and a matrix multiplication written from scratch
- Why `--release` matters: the same code runs several times faster once the compiler optimises it
- An honest comparison: Rust beats plain Python by a wide margin, and NumPy (which uses an optimised library) is faster than our simple loops

## Run it

From the root of the repository:

```bash
cargo run -q -p lesson-10-speed-dot-matmul             # debug build
cargo run -q --release -p lesson-10-speed-dot-matmul    # release build
python3 lesson-10-speed-dot-matmul/matmul_python.py     # plain Python and NumPy
```

## What you should see

Debug build:

```text
dot([1, 2, 3], [4, 5, 6]) = 32
matrix size: 256 x 256
checksum: 37748096.75
time: 142.3 ms
```

Release build:

```text
dot([1, 2, 3], [4, 5, 6]) = 32
matrix size: 256 x 256
checksum: 37748096.75
time: 19.1 ms
```

Python and NumPy:

```text
plain Python  checksum: 37748096.75  time: 1456.5 ms
NumPy         checksum: 37748096.75  time: 1.1 ms
```

The checksum is the same in every version. Times depend on your computer; the ones above come from one live run on a small cloud machine, so expect different numbers (and the same order: debug slowest, release much faster, NumPy fastest).

[Back to all lessons](../README.md)
