// Lesson 02: Variables and types
//
// What it does: creates variables of the common types and shows that a variable is fixed unless we say `mut`.
// What it needs: Rust (rustup).
// How to run:    cargo run -p lesson-02-variables-types
// What to expect: one line per variable, with the numbers written to two decimal places.

fn main() {
    // `let` makes a variable that cannot change. Rust works out the type itself: 0.1 is an f64, a 64-bit decimal number.
    let learning_rate = 0.1;

    // `mut` makes a variable that can change.
    let mut loss = 10.0;
    loss = loss - 2.5;

    // We can also write the type ourselves after a colon.
    let epochs: u32 = 5; // u32 is a whole number that is never negative
    let hidden_units: usize = 4; // usize is the type Rust uses for sizes and positions
    let is_training: bool = true; // true or false
    let model_name: &str = "tiny"; // a piece of text

    // Shadowing: a new `let` with the same name makes a fresh variable and can even change the type.
    let spaces = "   ";
    let spaces = spaces.len(); // now `spaces` is the number 3

    // A tuple groups values of different types; an array holds several values of one type.
    let point: (f64, f64) = (1.5, -0.5);
    let weights: [f64; 3] = [0.2, -0.4, 0.7];

    // Rust never mixes number types silently. `as` converts one type into another.
    let total_step = epochs as f64 * learning_rate;

    println!("learning_rate = {learning_rate:.2}");
    println!("loss          = {loss:.2}");
    println!("epochs        = {epochs}");
    println!("hidden_units  = {hidden_units}");
    println!("is_training   = {is_training}");
    println!("model_name    = {model_name}");
    println!("spaces        = {spaces}");
    println!("point         = ({:.1}, {:.1})", point.0, point.1);
    println!("weights       = {:?}", weights);
    println!("total_step    = {total_step:.2}");
}
