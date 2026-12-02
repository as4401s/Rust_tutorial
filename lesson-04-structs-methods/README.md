# Lesson 04: Structs and methods

A `struct` groups related values, like a small Python class without inheritance. This lesson builds a `Neuron`, the basic building block of a neural network.

## What you will learn

- Defining a `struct` and adding methods inside an `impl` block
- A `new` function (Rust's version of `__init__`) and a `forward` method with the ReLU activation
- Counting the parameters of a neuron

## Run it

From the root of the repository:

```bash
cargo run -q -p lesson-04-structs-methods
```

## What you should see

```text
input [1.0, 2.0]  -> output 0.10
input [-1.0, 2.0] -> output 0.00
parameters: 3
```

[Back to all lessons](../README.md)
