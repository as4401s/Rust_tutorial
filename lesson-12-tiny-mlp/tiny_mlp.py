"""Lesson 12 (Python twin): the same tiny network in NumPy.

What it does: runs the input [1.0, 2.0] through Dense 2->4, ReLU, Dense 4->1, Sigmoid with the same weights as main.rs.
What it needs: Python 3 and NumPy.
How to run:    python3 tiny_mlp.py
What to expect: the same shapes, parameter counts and numbers as the Rust program.
"""
import numpy as np

# Weights and biases, written out in full so that they match the Rust program.
w1 = np.array([[0.5, -0.25], [-0.3, 0.8], [0.2, 0.2], [-0.6, -0.4]])  # shape [4, 2]
b1 = np.array([0.1, 0.0, -0.1, 0.3])  # shape [4]
w2 = np.array([[0.7, -0.5, 0.3, 0.9]])  # shape [1, 4]
b2 = np.array([0.05])  # shape [1]


def main():
    x = np.array([1.0, 2.0])  # input, shape [2]
    h = w1 @ x + b1  # Dense 2 -> 4
    print("Dense 2 -> 4  shape", h.shape, "parameters", w1.size + b1.size, np.round(h, 4))
    h = np.maximum(h, 0.0)  # ReLU
    print("ReLU          shape", h.shape, "parameters", 0, np.round(h, 4))
    o = w2 @ h + b2  # Dense 4 -> 1
    print("Dense 4 -> 1  shape", o.shape, "parameters", w2.size + b2.size, np.round(o, 4))
    p = 1.0 / (1.0 + np.exp(-o))  # Sigmoid
    print("Sigmoid       shape", p.shape, "parameters", 0, np.round(p, 4))
    print("total parameters:", w1.size + b1.size + w2.size + b2.size)


if __name__ == "__main__":
    main()
