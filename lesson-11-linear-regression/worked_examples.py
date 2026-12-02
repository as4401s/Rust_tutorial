"""Lesson 11: the one-step worked example from the film, with every number shown.

What it does: fits the line y = w * x + b to three points (x = 1, 2, 3 and targets 3, 5, 7), starting from
w = 0 and b = 0, and walks through prediction, error, loss, gradient and one update step.
What it needs: Python 3 only.
How to run:    python3 worked_examples.py
What to expect: the same numbers as the first block printed by the Rust program (loss 27.6667, dw -22.6667,
               db -10.0000, then w 0.22667 and b 0.10000).
"""
xs = [1.0, 2.0, 3.0]
targets = [3.0, 5.0, 7.0]
w, b = 0.0, 0.0
learning_rate = 0.01
n = len(xs)

predictions = [w * x + b for x in xs]
errors = [p - t for p, t in zip(predictions, targets)]  # error = prediction minus target
squared = [e * e for e in errors]
loss = sum(squared) / n

print(f"start: w = {w:.0f}, b = {b:.0f}")
print(f"predictions      = {predictions}")
print(f"errors           = {errors}   (prediction minus target)")
print(f"squared errors   = {squared}")
print(f"loss             = ({squared[0]:.0f} + {squared[1]:.0f} + {squared[2]:.0f}) / {n} = {loss:.4f}")

error_times_x = [e * x for e, x in zip(errors, xs)]
dw = 2 * sum(error_times_x) / n
db = 2 * sum(errors) / n
print(f"error times x    = {error_times_x}")
print(f"dw = 2 * ({' + '.join(f'{v:.0f}' for v in error_times_x)}) / {n} = {dw:.4f}")
print(f"db = 2 * ({' + '.join(f'{v:.0f}' for v in errors)}) / {n} = {db:.4f}")

w = w - learning_rate * dw
b = b - learning_rate * db
print(f"after one step with learning rate {learning_rate}: w = {w:.5f}, b = {b:.5f}")
