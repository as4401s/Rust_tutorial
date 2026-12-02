# Lesson 14: Using every CPU core with Rayon

Rayon is a Rust library that turns `.iter()` into `.par_iter()` and spreads the work over all CPU cores. Rust's ownership rules make this safe: the compiler stops two threads from changing the same data.

## What you will learn

- Sum of squares of 50 million numbers on one core and on all cores
- `par_iter_mut` to change every value in place, with each thread owning its own piece
- Why the compiler rejects a thread that borrows data it might outlive (`compile_errors/thread_borrow.rs`)

## Run it

From the root of the repository:

```bash
cargo run -q --release -p lesson-14-parallel-rayon
```

## What you should see

One live run (this machine gave Rayon 2 worker threads, so the speed-up is about 2x; more cores give a bigger speed-up):

```text
rayon worker threads: 2
sum of squares, one core:  164175000000  in 74.0 ms
sum of squares, all cores: 164175000000  in 35.7 ms
same result: true
speed-up: 2.1x
scaled 50 million values into the range 0 to 1 in 22.0 ms, last value 1
```

`rustc thread_borrow.rs`, run inside `compile_errors/`:

```text
error[E0373]: closure may outlive the current function, but it borrows `weights`, which is owned by the current function
 --> thread_borrow.rs:7:32
  |
7 |     let worker = thread::spawn(|| {
  |                                ^^ may outlive borrowed value `weights`
8 |         println!("weights: {:?}", weights);
  |                                   ------- `weights` is borrowed here
  |
note: function requires argument type to outlive `'static`
 --> thread_borrow.rs:7:18
  |
7 |       let worker = thread::spawn(|| {
  |  __________________^
8 | |         println!("weights: {:?}", weights);
9 | |     });
  | |______^
help: to force the closure to take ownership of `weights` (and any other referenced variables), use the `move` keyword
  |
7 |     let worker = thread::spawn(move || {
  |                                ++++

error: aborting due to 1 previous error

For more information about this error, try `rustc --explain E0373`.
```

[Back to all lessons](../README.md)
