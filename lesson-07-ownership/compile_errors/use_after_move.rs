// Compile error 1: using a value after it moved.
// Try it with:  rustc use_after_move.rs
fn main() {
    let first_owner = String::from("tensor");
    let second_owner = first_owner;
    println!("{second_owner}");
    println!("{first_owner}");
}
