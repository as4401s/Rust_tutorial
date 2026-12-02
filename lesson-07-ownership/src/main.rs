// Lesson 07: Ownership, moves and borrowing
//
// What it does: shows the three ownership ideas of Rust on small values: each value has one owner,
// a move hands the value to a new owner, and a borrow lets other code look at it or change it for a while.
// What it needs: Rust (rustup).
// How to run:    cargo run -p lesson-07-ownership
// What to expect: lines that follow a text value and a list of numbers as they move, copy and get borrowed.
// The programs that Rust refuses to build are in the folder compile_errors (see the README).

/// Takes ownership of the String. When this function ends, the String is dropped (its memory is freed).
fn consume(label: String) -> usize {
    println!("consume() owns '{label}'");
    label.len()
} // `label` is dropped here

/// Borrows the String with `&`: the function can read it but the caller stays the owner.
fn length_of(label: &String) -> usize {
    label.len()
}

/// Borrows a list mutably with `&mut`: the function may change the numbers in place.
fn scale_in_place(values: &mut Vec<f64>, factor: f64) {
    for value in values.iter_mut() {
        *value *= factor;
    }
}

/// Borrows a slice `&[f64]`, the most flexible way to read a list: works for a Vec, an array or part of either.
fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
}

fn main() {
    // 1. Scope: a value lives until the end of the block that owns it.
    {
        let temporary = String::from("lives inside the braces");
        println!("inside the block: {temporary}");
    } // `temporary` is dropped here; using it below this line would not compile

    // 2. Move: assigning a String to a new name moves ownership. The old name can no longer be used.
    let first_owner = String::from("tensor");
    let second_owner = first_owner; // moved
    println!("second_owner = {second_owner}");
    // println!("{first_owner}"); // would not compile: value moved

    // 3. Clone: make a real copy when two owners are needed.
    let original = String::from("weights");
    let copy = original.clone();
    println!("original = {original}, copy = {copy}");

    // 4. Copy types: small values such as numbers are copied automatically, so they never move.
    let a = 5;
    let b = a;
    println!("a = {a}, b = {b}");

    // 5. Passing by value moves, passing a reference borrows.
    let name = String::from("gradient");
    println!("borrowed length = {}", length_of(&name)); // name is still ours afterwards
    println!("still usable: {name}");
    let consumed_length = consume(name); // name moves into the function
    println!("consume() returned {consumed_length}");

    // 6. Mutable borrow: one writer at a time.
    let mut values = vec![1.0, 2.0, 3.0];
    scale_in_place(&mut values, 10.0);
    println!("after scaling: {values:?}, mean = {:.1}", mean(&values));
}
