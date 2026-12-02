# Lesson 05: Enums, match, Option and Result

Rust has no hidden `None` values and no hidden exceptions. A value that might be missing is an `Option`, and an action that might fail returns a `Result`. The compiler makes sure you handle both.

## What you will learn

- `enum` with several variants, such as the activation functions ReLU, Sigmoid and Tanh
- `match`: Rust checks that you covered every case
- `Option<T>` for "maybe a value" and `Result<T, E>` for "a value or an error"

## Run it

From the root of the repository:

```bash
cargo run -q -p lesson-05-enums-match
```

## What you should see

```text
ReLU     of -1.0 = 0.000
Sigmoid  of -1.0 = 0.269
Tanh     of -1.0 = -0.762
10 / 4 = 2.5
1 / 0 gives None
learning rate 0.01 accepted
rejected: 'fast' is not a number
```

[Back to all lessons](../README.md)
