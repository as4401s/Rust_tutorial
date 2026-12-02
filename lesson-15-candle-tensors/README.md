# Lesson 15: Tensors and a tiny network with Candle

Candle is Hugging Face's machine learning library for Rust, with a PyTorch-like feel. This lesson rebuilds the network from lesson 12 with Candle tensors and layers. The same weights give the same answer.

## What you will learn

- Making tensors, reading their shapes and multiplying them with `matmul`
- Candle's `Linear` layer: weights have shape `[outputs, inputs]`, inputs have shape `[batch, features]`
- Counting parameters from the tensors themselves

## Run it

From the root of the repository:

```bash
cd lesson-15-candle-tensors
cargo run --release
```

## What you should see

```text
a has shape [2, 3]
b has shape [3, 2]
a x b has shape [2, 2] and values [[4.0, 5.0], [10.0, 11.0]]

input           shape [1, 2]  values [1.0, 2.0]
Dense 2 -> 4    shape [1, 4]  values [0.1, 1.3, 0.5, -1.1]
ReLU            shape [1, 4]  values [0.1, 1.3, 0.5, 0.0]
Dense 4 -> 1    shape [1, 1]  values [-0.38]
Sigmoid         shape [1, 1]  value  0.4061
total parameters: 17
```

This lesson is not part of the main workspace, so the earlier lessons build quickly without Candle. The first build downloads and compiles Candle, which takes a few minutes; later runs are fast.

[Back to all lessons](../README.md)
