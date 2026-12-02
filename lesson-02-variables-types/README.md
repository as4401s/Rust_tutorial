# Lesson 02: Variables and types

In Python you write `learning_rate = 0.1`. In Rust you write `let learning_rate = 0.1;`. Variables are fixed unless you ask for `mut`, and every value has one clear type.

## What you will learn

- `let`, `let mut` and why Rust protects values from accidental changes
- Number types such as `f64` (a decimal number) and `usize` (sizes and positions), plus `bool` and `&str` (text)
- Shadowing, tuples, arrays and converting between types with `as`

## Run it

From the root of the repository:

```bash
cargo run -q -p lesson-02-variables-types
```

## What you should see

```text
learning_rate = 0.10
loss          = 7.50
epochs        = 5
hidden_units  = 4
is_training   = true
model_name    = tiny
spaces        = 3
point         = (1.5, -0.5)
weights       = [0.2, -0.4, 0.7]
total_step    = 0.50
```

[Back to all lessons](../README.md)
