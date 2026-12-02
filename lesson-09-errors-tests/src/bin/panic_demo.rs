// Lesson 09 (extra): what a panic looks like.
//
// What it does: asks for the eleventh item of a list that holds three items. Rust stops the program at once
// with a clear message instead of reading memory that belongs to something else.
// How to run: cargo run -p lesson-09-errors-tests --bin panic_demo
// What to expect: a "panicked" message that names this file and the line, then exit code 101.

fn main() {
    let scores = vec![0.7, 0.9, 0.4];
    let position = scores.len() + 8; // position 11
    println!("asking for item number {position}");
    println!("{}", scores[position]);
}
