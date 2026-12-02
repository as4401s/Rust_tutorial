"""Lesson 17, step 1: train a tiny network in Python and export it for Rust.

What it does: makes 200 points in four blobs (class 1 when x and y have opposite signs, the "XOR" pattern),
trains a 2 -> 4 -> 1 network with plain NumPy gradient descent, and writes data/model.json and data/samples.json.
What it needs: Python 3 and NumPy.
How to run:    python3 train_export.py
What to expect: the loss going down, an accuracy above 95 percent, and two JSON files.
"""
import json
import os

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))


def make_data(rng, n=200):
    """Four blobs around (+1,+1), (-1,-1), (+1,-1), (-1,+1). Label 1 when the signs differ."""
    centres = rng.choice([-1.0, 1.0], size=(n, 2))
    points = centres + rng.normal(0.0, 0.35, size=(n, 2))
    labels = (centres[:, 0] * centres[:, 1] < 0).astype(float)
    return points, labels


def forward(x, w1, b1, w2, b2):
    """Dense 2->4, tanh, Dense 4->1, sigmoid. Returns hidden activations and probabilities."""
    h = np.tanh(x @ w1.T + b1)
    p = 1.0 / (1.0 + np.exp(-(h @ w2.T + b2)))
    return h, p[:, 0]


def main():
    rng = np.random.default_rng(7)
    x, y = make_data(rng)
    mean, std = x.mean(axis=0), x.std(axis=0)
    xs = (x - mean) / std  # standardize the inputs

    w1 = rng.normal(0.0, 0.8, size=(4, 2))
    b1 = np.zeros(4)
    w2 = rng.normal(0.0, 0.8, size=(1, 4))
    b2 = np.zeros(1)
    lr = 0.5
    for epoch in range(2001):
        h, p = forward(xs, w1, b1, w2, b2)
        loss = -np.mean(y * np.log(p + 1e-12) + (1 - y) * np.log(1 - p + 1e-12))
        if epoch % 500 == 0:
            print(f"epoch {epoch:4d}  loss {loss:.4f}  accuracy {np.mean((p > 0.5) == (y > 0.5)):.3f}")
        d_out = (p - y)[:, None] / len(y)          # gradient at the output (sigmoid + cross-entropy)
        g_w2 = d_out.T @ h
        g_b2 = d_out.sum(axis=0)
        d_h = (d_out @ w2) * (1 - h ** 2)          # backpropagate through tanh
        g_w1 = d_h.T @ xs
        g_b1 = d_h.sum(axis=0)
        w1 -= lr * g_w1
        b1 -= lr * g_b1
        w2 -= lr * g_w2
        b2 -= lr * g_b2

    model = dict(mean=mean.tolist(), std=std.tolist(), w1=w1.tolist(), b1=b1.tolist(), w2=w2.tolist(), b2=b2.tolist())
    samples_x = np.array([[1.0, 1.0], [-1.0, 1.0], [1.2, -0.8], [-0.9, -1.1], [0.1, 0.2]])
    _, probs = forward((samples_x - mean) / std, w1, b1, w2, b2)
    samples = dict(inputs=samples_x.tolist(), python_probabilities=probs.tolist())
    with open(os.path.join(HERE, "data", "model.json"), "w") as f:
        json.dump(model, f)
    with open(os.path.join(HERE, "data", "samples.json"), "w") as f:
        json.dump(samples, f)
    print("wrote data/model.json and data/samples.json")
    print("python probabilities:", [round(float(v), 6) for v in probs])


if __name__ == "__main__":
    main()
