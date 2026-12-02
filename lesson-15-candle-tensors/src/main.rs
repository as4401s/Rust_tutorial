// Lesson 15: Tensors and a tiny network with Candle, Hugging Face's machine learning library for Rust
//
// What it does: makes two small tensors, multiplies them, and then rebuilds the network from lesson 12 with
// Candle's ready-made Linear layers. The same weights give the same answer, 0.4061, and the same 17 parameters.
// What it needs: Rust (rustup). Cargo downloads Candle the first time, which takes a few minutes to compile.
// How to run:    cd lesson-15-candle-tensors && cargo run --release
// What to expect: shapes, the matrix product [[4, 5], [10, 11]], the layer outputs and "total parameters: 17".
//
// This lesson sits outside the main workspace on purpose, so the earlier lessons build quickly without Candle.

use candle_core::{Device, Result, Tensor};
use candle_nn::{Linear, Module, ops};

/// Candle stores numbers as f32, which carry tiny rounding differences (like -1.1000001).
/// This helper rounds to four decimals so the printed table is easy to read.
fn rounded(tensor: &Tensor) -> Result<Vec<f32>> {
    let values = tensor.flatten_all()?.to_vec1::<f32>()?;
    Ok(values.iter().map(|value| (value * 10_000.0).round() / 10_000.0).collect())
}

fn main() -> Result<()> {
    // A device says where the numbers live. Cpu works everywhere; Candle can also use a GPU.
    let device = Device::Cpu;

    // 1. Tensors: a grid of numbers with a shape. Here a is 2 rows by 3 columns and b is 3 rows by 2 columns.
    let a = Tensor::new(&[[1f32, 2., 3.], [4., 5., 6.]], &device)?;
    let b = Tensor::new(&[[1f32, 0.], [0., 1.], [1., 1.]], &device)?;
    println!("a has shape {:?}", a.dims());
    println!("b has shape {:?}", b.dims());

    // matmul is the matrix multiplication from lesson 10: [2, 3] times [3, 2] gives [2, 2].
    let product = a.matmul(&b)?;
    println!("a x b has shape {:?} and values {:?}", product.dims(), product.to_vec2::<f32>()?);

    // 2. The tiny network from lesson 12, built from Candle layers with the same weights.
    // A Linear layer stores weights with shape [outputs, inputs] and a bias with shape [outputs].
    let layer1 = Linear::new(
        Tensor::new(&[[0.5f32, -0.25], [-0.3, 0.8], [0.2, 0.2], [-0.6, -0.4]], &device)?,
        Some(Tensor::new(&[0.1f32, 0.0, -0.1, 0.3], &device)?),
    );
    let layer2 = Linear::new(
        Tensor::new(&[[0.7f32, -0.5, 0.3, 0.9]], &device)?,
        Some(Tensor::new(&[0.05f32], &device)?),
    );

    // Candle layers work on a batch of inputs: shape [batch, features]. One input with two features is [1, 2].
    let input = Tensor::new(&[[1f32, 2.0]], &device)?;
    println!("\ninput           shape {:?}  values {:?}", input.dims(), rounded(&input)?);

    let hidden = layer1.forward(&input)?;
    println!("Dense 2 -> 4    shape {:?}  values {:?}", hidden.dims(), rounded(&hidden)?);

    let activated = hidden.relu()?;
    println!("ReLU            shape {:?}  values {:?}", activated.dims(), rounded(&activated)?);

    let score = layer2.forward(&activated)?;
    println!("Dense 4 -> 1    shape {:?}  values {:?}", score.dims(), rounded(&score)?);

    let probability = ops::sigmoid(&score)?;
    println!("Sigmoid         shape {:?}  value  {:.4}", probability.dims(), rounded(&probability)?[0]);

    // 3. Counting parameters: add up every number stored in the weights and biases.
    let tensors = [
        layer1.weight(),
        layer1.bias().expect("layer1 has a bias"),
        layer2.weight(),
        layer2.bias().expect("layer2 has a bias"),
    ];
    let total: usize = tensors.iter().map(|tensor| tensor.elem_count()).sum();
    println!("total parameters: {total}");

    Ok(())
}
