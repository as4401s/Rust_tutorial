// Compile error 4: changing a variable that was not declared with `mut`.
// Try it with:  rustc change_immutable.rs
fn main() {
    let learning_rate = 0.1;
    println!("{learning_rate}");
    learning_rate = 0.2;
    println!("{learning_rate}");
}
