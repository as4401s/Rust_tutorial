# Lesson 09: Errors, the ? operator and tests

Rust handles failure with values, not surprises. A function that can fail returns a `Result`, and the `?` operator passes a failure to the caller in one character. Tests live next to the code and run with `cargo test`.

## What you will learn

- A custom error `enum` with a readable message (`Display`)
- The `?` operator for parsing a row of numbers and computing its mean
- `#[test]` functions and `cargo test`, plus a `panic` for a bug the program cannot recover from

## Run it

From the root of the repository:

```bash
cargo run -q -p lesson-09-errors-tests          # the main program
cargo test -p lesson-09-errors-tests            # the three tests
cargo run -q -p lesson-09-errors-tests --bin panic_demo   # a program that panics on purpose
```

## What you should see

Main program:

```text
row '1.5, 2.0, 3.5' has mean 2.33
row '1.5, oops, 3.5' failed: 'oops' is not a number
row '' failed: the row is empty
```

Tests:

```text
   Compiling lesson-09-errors-tests v0.1.0 (/path/to/Rust_tutorial/lesson-09-errors-tests)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.41s
     Running unittests src/main.rs (target/debug/deps/lesson_09_errors_tests-ac460f9eab601ddc)
running 3 tests
test tests::bad_number_is_reported ... ok
test tests::empty_row_is_reported ... ok
test tests::mean_of_a_good_row ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running unittests src/bin/panic_demo.rs (target/debug/deps/panic_demo-01feb8daeb121029)
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

The panic (exit code 101; the long backtrace is shortened here, run it to see all of it):

```text
asking for item number 11

thread 'main' (1723) panicked at lesson-09-errors-tests/src/bin/panic_demo.rs:12:26:
index out of bounds: the len is 3 but the index is 11
...
exit 101
```

[Back to all lessons](../README.md)
