# Lesson 11: Training a model with gradient descent

The learning loop in about 40 lines: predict, measure the loss, find the gradient, take a small step. The program fits a line `y = w * x + b` to ten noisy points.

## What you will learn

- Prediction, error, loss (the average of squared errors), gradient and learning rate
- One training step worked out with small numbers (also in `worked_examples.py`)
- A full training run where `w` moves towards 2 and `b` towards 1

## Run it

From the root of the repository:

```bash
cargo run -q --release -p lesson-11-linear-regression
python3 lesson-11-linear-regression/linear_regression.py     # Python twin, identical output
python3 lesson-11-linear-regression/worked_examples.py      # the one-step example with every number shown
```

## What you should see

Rust (the Python twin prints exactly the same lines):

```text
start: w = 0, b = 0
predictions = [0.0, 0.0, 0.0]
loss = 27.6667
gradient: dw = -22.6667, db = -10.0000
after one step with learning rate 0.01: w = 0.22667, b = 0.10000

epoch   0  loss  133.2010  w 0.0000  b 0.0000
epoch 200  loss    0.0749  w 2.0332  b 0.7984
epoch 400  loss    0.0623  w 2.0095  b 0.9474
epoch 600  loss    0.0610  w 2.0018  b 0.9954
epoch 800  loss    0.0609  w 1.9994  b 1.0108
epoch 1000  loss    0.0609  w 1.9986  b 1.0158
```

`worked_examples.py`:

```text
start: w = 0, b = 0
predictions      = [0.0, 0.0, 0.0]
errors           = [-3.0, -5.0, -7.0]   (prediction minus target)
squared errors   = [9.0, 25.0, 49.0]
loss             = (9 + 25 + 49) / 3 = 27.6667
error times x    = [-3.0, -10.0, -21.0]
dw = 2 * (-3 + -10 + -21) / 3 = -22.6667
db = 2 * (-3 + -5 + -7) / 3 = -10.0000
after one step with learning rate 0.01: w = 0.22667, b = 0.10000
```

[Back to all lessons](../README.md)
