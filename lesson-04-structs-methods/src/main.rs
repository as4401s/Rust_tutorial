// Lesson 04: Structs and methods
//
// What it does: builds one artificial neuron, the basic building block of a neural network, as a struct with methods.
// What it needs: Rust (rustup).
// How to run:    cargo run -p lesson-04-structs-methods
// What to expect: the output of one neuron for two different inputs, and its parameter count.

/// A neuron holds one weight for every input and one bias.
struct Neuron {
    weights: Vec<f64>,
    bias: f64,
}

// `impl` is where the methods of a struct live (like methods inside a Python class).
impl Neuron {
    /// Creates a neuron. `Self` means "the type we are writing methods for".
    fn new(weights: Vec<f64>, bias: f64) -> Self {
        Self { weights, bias }
    }

    /// Multiplies every input by its weight, adds the bias, and applies ReLU (negative results become zero).
    /// `&self` means the method only reads the neuron.
    fn forward(&self, inputs: &[f64]) -> f64 {
        let mut total = self.bias;
        for (weight, input) in self.weights.iter().zip(inputs.iter()) {
            total += weight * input;
        }
        total.max(0.0) // ReLU: keep positive numbers, turn negative numbers into 0
    }

    /// Counts the adjustable numbers inside the neuron: one per weight plus the bias.
    fn parameter_count(&self) -> usize {
        self.weights.len() + 1
    }
}

fn main() {
    let neuron = Neuron::new(vec![0.5, -0.25], 0.1);

    let first = neuron.forward(&[1.0, 2.0]); // 0.5*1 - 0.25*2 + 0.1 = 0.1
    let second = neuron.forward(&[-1.0, 2.0]); // -0.5 - 0.5 + 0.1 = -0.9, ReLU turns it into 0
    println!("input [1.0, 2.0]  -> output {first:.2}");
    println!("input [-1.0, 2.0] -> output {second:.2}");
    println!("parameters: {}", neuron.parameter_count());
}
