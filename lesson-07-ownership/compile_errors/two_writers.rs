// Compile error 2: two mutable borrows of the same list at the same time.
// Try it with:  rustc two_writers.rs
fn main() {
    let mut values = vec![1.0, 2.0, 3.0];
    let first_writer = &mut values;
    let second_writer = &mut values;
    first_writer.push(4.0);
    second_writer.push(5.0);
}
