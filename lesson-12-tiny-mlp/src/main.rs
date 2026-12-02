// Lesson 12: A tiny neural network (forward pass) with shapes and parameter counts
//
// What it does: builds a network with two inputs, four hidden neurons and one output, runs one input through it,
// and prints the shape after every layer and the number of parameters in each layer.
// What it needs: Rust (rustup). The Python twin (tiny_mlp.py) needs Python 3 and NumPy.
// How to run:    cargo run -p lesson-12-tiny-mlp
// What to expect: a table of layers, the total of 17 parameters, and the value -0.38 before the sigmoid and 0.4061 after it.

/// Every layer turns a list of numbers into another list, reports its output shape and its parameter count.
trait Layer {
    fn forward(&self, input: &[f64]) -> Vec<f64>;
    fn name(&self) -> String;
    fn parameter_count(&self) -> usize;
}

/// A dense layer: every output neuron has one weight for every input, plus a bias.
struct Dense {
    weights: Vec<Vec<f64>>, // one row of weights per output neuron: shape [outputs][inputs]
    biases: Vec<f64>,       // one bias per output neuron: shape [outputs]
}

struct Relu;
struct Sigmoid;

impl Layer for Dense {
    fn forward(&self, input: &[f64]) -> Vec<f64> {
        self.weights
            .iter()
            .zip(&self.biases)
            .map(|(row, bias)| row.iter().zip(input).map(|(w, x)| w * x).sum::<f64>() + bias)
            .collect()
    }
    fn name(&self) -> String {
        format!("Dense {} -> {}", self.weights[0].len(), self.weights.len())
    }
    fn parameter_count(&self) -> usize {
        self.weights.len() * self.weights[0].len() + self.biases.len()
    }
}

impl Layer for Relu {
    fn forward(&self, input: &[f64]) -> Vec<f64> {
        input.iter().map(|x| x.max(0.0)).collect()
    }
    fn name(&self) -> String {
        "ReLU".to_string()
    }
    fn parameter_count(&self) -> usize {
        0
    }
}

impl Layer for Sigmoid {
    fn forward(&self, input: &[f64]) -> Vec<f64> {
        input.iter().map(|x| 1.0 / (1.0 + (-x).exp())).collect()
    }
    fn name(&self) -> String {
        "Sigmoid".to_string()
    }
    fn parameter_count(&self) -> usize {
        0
    }
}

fn main() {
    let network: Vec<Box<dyn Layer>> = vec![
        Box::new(Dense {
            weights: vec![vec![0.5, -0.25], vec![-0.3, 0.8], vec![0.2, 0.2], vec![-0.6, -0.4]],
            biases: vec![0.1, 0.0, -0.1, 0.3],
        }),
        Box::new(Relu),
        Box::new(Dense {
            weights: vec![vec![0.7, -0.5, 0.3, 0.9]],
            biases: vec![0.05],
        }),
        Box::new(Sigmoid),
    ];

    let mut values = vec![1.0, 2.0];
    let mut total_parameters = 0;
    println!("{:<14} {:<8} {:>10}  values", "layer", "shape", "parameters");
    println!("{:<14} {:<8} {:>10}  {:?}", "input", format!("[{}]", values.len()), 0, values);
    for layer in network.iter() {
        values = layer.forward(&values);
        total_parameters += layer.parameter_count();
        let rounded: Vec<f64> = values.iter().map(|v| (v * 10000.0).round() / 10000.0).collect();
        println!(
            "{:<14} {:<8} {:>10}  {:?}",
            layer.name(),
            format!("[{}]", values.len()),
            layer.parameter_count(),
            rounded
        );
    }
    println!("total parameters: {total_parameters}");
}
