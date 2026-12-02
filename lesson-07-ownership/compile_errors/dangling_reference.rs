// Compile error 3: a reference that would point at memory that no longer exists.
// Try it with:  rustc dangling_reference.rs
fn main() {
    let reference;
    {
        let label = String::from("temporary");
        reference = &label;
    } // `label` is cleaned up here, so `reference` would point at nothing
    println!("{reference}");
}
