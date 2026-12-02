// Lesson 01: Hello, Cargo
//
// What it does: prints three lines of text, the smallest useful Rust program.
// What it needs: Rust installed with rustup (it brings cargo, the build tool).
// How to run:    cargo run -p lesson-01-hello-cargo
// What to expect: three lines of text on the screen.

/// Every Rust program starts in a function called `main`.
fn main() {
    // `println!` prints one line. The "!" shows that it is a macro, a piece of code that writes code.
    println!("Hello, Rust!");

    // `let` creates a variable. The braces `{}` in the text are filled with the value after the comma.
    let learner_number = 1;
    println!("Welcome, learner number {}.", learner_number);

    // A variable name can also sit directly inside the braces.
    let language = "Rust";
    println!("{language} is a compiled language.");
}
