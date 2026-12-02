// Lesson 05: Enums, match, Option and Result
//
// What it does: chooses an activation function with an enum, and handles missing values and bad input without exceptions.
// What it needs: Rust (rustup).
// How to run:    cargo run -p lesson-05-enums-match
// What to expect: activation results, a safe division, and two attempts to read a number from text.

/// An enum is a type with a fixed list of possible values.
enum Activation {
    Relu,
    Sigmoid,
    Tanh,
}

/// `match` checks every possible case. The compiler refuses to build if a case is missing.
fn apply(activation: &Activation, x: f64) -> f64 {
    match activation {
        Activation::Relu => x.max(0.0),
        Activation::Sigmoid => 1.0 / (1.0 + (-x).exp()),
        Activation::Tanh => x.tanh(),
    }
}

/// `Option` replaces Python's `None`: the answer is either `Some(value)` or `None`.
fn safe_divide(a: f64, b: f64) -> Option<f64> {
    if b == 0.0 { None } else { Some(a / b) }
}

/// `Result` replaces exceptions: the answer is either `Ok(value)` or `Err(message)`.
fn parse_learning_rate(text: &str) -> Result<f64, String> {
    match text.trim().parse::<f64>() {
        Ok(value) if value > 0.0 => Ok(value),
        Ok(_) => Err(format!("'{text}' is not positive")),
        Err(_) => Err(format!("'{text}' is not a number")),
    }
}

fn main() {
    let choices = [
        ("ReLU", Activation::Relu),
        ("Sigmoid", Activation::Sigmoid),
        ("Tanh", Activation::Tanh),
    ];
    for (name, activation) in &choices {
        println!("{name:8} of -1.0 = {:.3}", apply(activation, -1.0));
    }

    // The caller must look inside the Option before using the number.
    match safe_divide(10.0, 4.0) {
        Some(value) => println!("10 / 4 = {value}"),
        None => println!("cannot divide by zero"),
    }
    match safe_divide(1.0, 0.0) {
        Some(value) => println!("1 / 0 = {value}"),
        None => println!("1 / 0 gives None"),
    }

    // The same idea for input that might be wrong.
    for text in ["0.01", "fast"] {
        match parse_learning_rate(text) {
            Ok(value) => println!("learning rate {value} accepted"),
            Err(message) => println!("rejected: {message}"),
        }
    }
}
