# Lesson 08: Traits and generics

A `trait` describes what a type can do, like an interface. Generics let one function work for many types. Together they let you build a model out of layers that all share the same `forward` method.

## What you will learn

- `trait Layer` with two implementations (`Affine` and `Relu`)
- `Vec<Box<dyn Layer>>`: a list of different layers called the same way
- A generic function `largest<T: PartialOrd + Copy>` that works for whole numbers and decimals

## Run it

From the root of the repository:

```bash
cargo run -q -p lesson-08-traits-generics
```

## What you should see

```text
input: [-1.0, 0.5, 2.0]
after Affine(scale=2, offset=-1)     -> [-3.0, 0.0, 3.0]
after Relu                           -> [0.0, 0.0, 3.0]
largest integer: 9
largest decimal: 0.9
```

[Back to all lessons](../README.md)
