// Lesson 03: Control flow
//
// What it does: uses `if`, `for`, `while` and `loop` to run a tiny training loop where the loss halves each epoch.
// What it needs: Rust (rustup).
// How to run:    cargo run -p lesson-03-control-flow
// What to expect: the sum of squares, a loop over epochs, and a message when the loss is small enough.

fn main() {
    // `for` walks through a range. 1..=5 means 1, 2, 3, 4, 5 (the "=" includes the last number).
    let mut sum_of_squares = 0;
    for n in 1..=5 {
        sum_of_squares += n * n;
    }
    println!("sum of squares from 1 to 5 = {sum_of_squares}");

    // `if` is an expression: it gives back a value, so it can sit on the right side of `let`.
    let batch_size = 32;
    let size_label = if batch_size >= 64 { "large" } else { "small" };
    println!("batch size {batch_size} is {size_label}");

    // `while` repeats as long as its condition is true.
    let mut loss = 8.0_f64;
    let mut epoch = 0;
    while loss > 1.0 {
        loss = loss / 2.0;
        epoch += 1;
        println!("epoch {epoch}: loss = {loss:.3}");
    }

    // `loop` repeats forever until we `break`; `break` can hand back a value.
    let mut tries = 0;
    let answer = loop {
        tries += 1;
        if tries * tries > 50 {
            break tries;
        }
    };
    println!("first number whose square is above 50: {answer}");
}
