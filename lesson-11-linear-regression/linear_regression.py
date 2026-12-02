"""Lesson 11 (Python twin): gradient descent for a line y = w * x + b, in plain Python.

What it does: runs the same steps as main.rs so the two programs can be compared line by line.
What it needs: Python 3 only (no libraries).
How to run:    python3 linear_regression.py
What to expect: the same numbers as the Rust program.
"""


def predict(w, b, xs):
    """Predictions of the line for every x."""
    return [w * x + b for x in xs]


def loss(predictions, targets):
    """Average of the squared errors."""
    return sum((p - t) ** 2 for p, t in zip(predictions, targets)) / len(predictions)


def gradient(w, b, xs, targets):
    """Gradient of the loss with respect to w and b."""
    n = len(xs)
    errors = [p - t for p, t in zip(predict(w, b, xs), targets)]
    dw = 2.0 * sum(e * x for e, x in zip(errors, xs)) / n
    db = 2.0 * sum(errors) / n
    return dw, db


def main():
    # One step with three points (y = 2x + 1)
    xs, targets = [1.0, 2.0, 3.0], [3.0, 5.0, 7.0]
    w, b, learning_rate = 0.0, 0.0, 0.01
    print(f"start: w = {w:.0f}, b = {b:.0f}")
    print(f"predictions = {predict(w, b, xs)}")
    print(f"loss = {loss(predict(w, b, xs), targets):.4f}")
    dw, db = gradient(w, b, xs, targets)
    print(f"gradient: dw = {dw:.4f}, db = {db:.4f}")
    w -= learning_rate * dw
    b -= learning_rate * db
    print(f"after one step with learning rate {learning_rate}: w = {w:.5f}, b = {b:.5f}")

    # Full training on ten points with a little noise
    xs = [float(i) for i in range(10)]
    noise = [0.3, -0.2, 0.1, -0.4, 0.2, 0.0, -0.1, 0.4, -0.3, 0.1]
    targets = [2.0 * x + 1.0 + n for x, n in zip(xs, noise)]
    w, b = 0.0, 0.0
    print()
    for epoch in range(1001):
        if epoch % 200 == 0:
            print(f"epoch {epoch:3d}  loss {loss(predict(w, b, xs), targets):9.4f}  w {w:.4f}  b {b:.4f}")
        dw, db = gradient(w, b, xs, targets)
        w -= learning_rate * dw
        b -= learning_rate * db


if __name__ == "__main__":
    main()
