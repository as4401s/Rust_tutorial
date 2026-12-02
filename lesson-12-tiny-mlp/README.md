# Lesson 12: A tiny neural network (forward pass)

A small network with two inputs, four hidden neurons and one output, written from scratch. The program prints the shape after every layer and counts the parameters, the same way you will read any model summary.

## What you will learn

- Dense layers, ReLU and sigmoid, and the shape of the data after each step
- Parameter counting: Dense 2 to 4 has 2 x 4 + 4 = 12, Dense 4 to 1 has 4 x 1 + 1 = 5, total 17
- A Python (NumPy) twin that prints the same values

## Run it

From the root of the repository:

```bash
cargo run -q -p lesson-12-tiny-mlp
python3 lesson-12-tiny-mlp/tiny_mlp.py
```

## What you should see

Rust:

```text
layer          shape    parameters  values
input          [2]               0  [1.0, 2.0]
Dense 2 -> 4   [4]              12  [0.1, 1.3, 0.5, -1.1]
ReLU           [4]               0  [0.1, 1.3, 0.5, 0.0]
Dense 4 -> 1   [1]               5  [-0.38]
Sigmoid        [1]               0  [0.4061]
total parameters: 17
```

Python twin (same numbers):

```text
Dense 2 -> 4  shape (4,) parameters 12 [ 0.1  1.3  0.5 -1.1]
ReLU          shape (4,) parameters 0 [0.1 1.3 0.5 0. ]
Dense 4 -> 1  shape (1,) parameters 5 [-0.38]
Sigmoid       shape (1,) parameters 0 [0.4061]
total parameters: 17
```

[Back to all lessons](../README.md)
