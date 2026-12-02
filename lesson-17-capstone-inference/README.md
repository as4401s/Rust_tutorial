# Lesson 17: Capstone, train in Python and run inference in Rust

A common real-world pattern: train a model in Python, save its weights, and run it in Rust. Python trains a 2 -> 4 -> 1 network with NumPy and writes `data/model.json`; Rust loads the file with `serde_json`, predicts, and the two languages are compared.

## What you will learn

- `serde` and `serde_json`: turning JSON into Rust structs in a few lines
- Running the saved network in Rust and checking every probability against Python
- The whole path from training to a small, fast program

## Run it

From the root of the repository:

```bash
pip install numpy                              # once
python3 lesson-17-capstone-inference/train_export.py     # optional: the data files are included
cargo run -q --release -p lesson-17-capstone-inference
```

## What you should see

Training in Python (`train_export.py`):

```text
epoch    0  loss 1.1147  accuracy 0.465
epoch  500  loss 0.0171  accuracy 1.000
epoch 1000  loss 0.0087  accuracy 1.000
epoch 1500  loss 0.0059  accuracy 1.000
epoch 2000  loss 0.0045  accuracy 1.000
wrote data/model.json and data/samples.json
python probabilities: [1.8e-05, 0.999692, 0.999752, 0.000692, 0.135553]
```

Inference in Rust:

```text
network: [2] -> Dense 2->4 [4] -> tanh [4] -> Dense 4->1 [1] -> sigmoid [1], parameters: 17
input [1.0, 1.0]  rust 0.000018  python 0.000018
input [-1.0, 1.0]  rust 0.999692  python 0.999692
input [1.2, -0.8]  rust 0.999752  python 0.999752
input [-0.9, -1.1]  rust 0.000692  python 0.000692
input [0.1, 0.2]  rust 0.135553  python 0.135553
largest difference between Rust and Python: 5.551115123125783e-17
```

[Back to all lessons](../README.md)
