// Lesson 17: Capstone, train in Python and run inference in Rust
//
// What it does: loads the weights that train_export.py saved as JSON, runs five new points through the same
// 2 -> 4 -> 1 network in Rust, and compares every probability with the one Python computed.
// What it needs: Rust (rustup) and the two files in the data folder (they are included; make new ones with train_export.py).
// How to run:    cargo run --release -p lesson-17-capstone-inference
// What to expect: the shapes, 17 parameters, five probabilities, and a largest difference near 1e-16.

use serde::Deserialize;
use std::fs;

/// The saved model. `Deserialize` lets serde_json fill this struct straight from the JSON text.
#[derive(Deserialize)]
struct Model {
    mean: Vec<f64>,
    std: Vec<f64>,
    w1: Vec<Vec<f64>>, // shape [4][2]
    b1: Vec<f64>,      // shape [4]
    w2: Vec<Vec<f64>>, // shape [1][4]
    b2: Vec<f64>,      // shape [1]
}

/// Five test points and the probabilities that Python computed for them.
#[derive(Deserialize)]
struct Samples {
    inputs: Vec<Vec<f64>>,
    python_probabilities: Vec<f64>,
}

impl Model {
    /// Standardize the input, then Dense 2 -> 4, tanh, Dense 4 -> 1, sigmoid. Returns the probability of class 1.
    fn predict(&self, input: &[f64]) -> f64 {
        let standardized: Vec<f64> = input
            .iter()
            .zip(self.mean.iter().zip(&self.std))
            .map(|(x, (m, s))| (x - m) / s)
            .collect();
        let hidden: Vec<f64> = self
            .w1
            .iter()
            .zip(&self.b1)
            .map(|(row, b)| (row.iter().zip(&standardized).map(|(w, x)| w * x).sum::<f64>() + b).tanh())
            .collect();
        let logit: f64 = self.w2[0].iter().zip(&hidden).map(|(w, h)| w * h).sum::<f64>() + self.b2[0];
        1.0 / (1.0 + (-logit).exp())
    }

    /// Weights plus biases of both Dense layers.
    fn parameter_count(&self) -> usize {
        self.w1.len() * self.w1[0].len() + self.b1.len() + self.w2.len() * self.w2[0].len() + self.b2.len()
    }
}

/// `Box<dyn Error>` means "any kind of error"; the `?` operator passes a failed file read or parse straight to main.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/data");
    let model: Model = serde_json::from_str(&fs::read_to_string(format!("{folder}/model.json"))?)?;
    let samples: Samples = serde_json::from_str(&fs::read_to_string(format!("{folder}/samples.json"))?)?;

    println!(
        "network: [2] -> Dense 2->4 [4] -> tanh [4] -> Dense 4->1 [1] -> sigmoid [1], parameters: {}",
        model.parameter_count()
    );

    let mut largest_difference = 0.0_f64;
    for (input, python_value) in samples.inputs.iter().zip(&samples.python_probabilities) {
        let rust_value = model.predict(input);
        let difference = (rust_value - python_value).abs();
        largest_difference = largest_difference.max(difference);
        println!("input {:?}  rust {:.6}  python {:.6}", input, rust_value, python_value);
    }
    println!("largest difference between Rust and Python: {largest_difference:e}");
    Ok(())
}
