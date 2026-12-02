// Lesson 08: Traits and generics
//
// What it does: defines a `Layer` trait (a promise of behaviour), two layer types that keep the promise,
// and a generic function that works for any type that can be compared.
// What it needs: Rust (rustup).
// How to run:    cargo run -p lesson-08-traits-generics
// What to expect: a two-layer pipeline applied to three numbers, then the largest value of two different lists.

/// A trait lists the methods a type must offer. It plays the role that duck typing plays in Python,
/// but the compiler checks the promise before the program runs.
trait Layer {
    /// Turns a list of numbers into a new list of numbers.
    fn forward(&self, input: &[f64]) -> Vec<f64>;
    /// A short name for printing.
    fn name(&self) -> String;
}

/// Doubles every number and adds an offset.
struct Affine {
    scale: f64,
    offset: f64,
}

/// Replaces every negative number with zero.
struct Relu;

impl Layer for Affine {
    fn forward(&self, input: &[f64]) -> Vec<f64> {
        input.iter().map(|x| x * self.scale + self.offset).collect()
    }
    fn name(&self) -> String {
        format!("Affine(scale={}, offset={})", self.scale, self.offset)
    }
}

impl Layer for Relu {
    fn forward(&self, input: &[f64]) -> Vec<f64> {
        input.iter().map(|x| x.max(0.0)).collect()
    }
    fn name(&self) -> String {
        "Relu".to_string()
    }
}

/// A generic function: `T` stands for any type that can be compared (`PartialOrd`) and copied (`Copy`).
fn largest<T: PartialOrd + Copy>(items: &[T]) -> T {
    let mut best = items[0];
    for &item in items {
        if item > best {
            best = item;
        }
    }
    best
}

fn main() {
    // A list of boxed layers: `Box<dyn Layer>` means "any layer that keeps the promise".
    let pipeline: Vec<Box<dyn Layer>> = vec![
        Box::new(Affine { scale: 2.0, offset: -1.0 }),
        Box::new(Relu),
    ];

    let mut values = vec![-1.0, 0.5, 2.0];
    println!("input: {values:?}");
    for layer in &pipeline {
        values = layer.forward(&values);
        println!("after {:30} -> {values:?}", layer.name());
    }

    // The same generic function works for whole numbers and for decimal numbers.
    println!("largest integer: {}", largest(&[3, 9, 4]));
    println!("largest decimal: {}", largest(&[0.2, 0.9, 0.4]));
}
