# Lesson 06: Collections, iterators and closures

`Vec` is Rust's list and `HashMap` is its dictionary. Iterator chains with `map`, `filter` and `sum` feel like Python comprehensions.

## What you will learn

- Building and reading a `Vec`, computing a mean and a standard deviation
- Filtering with closures (`|x| x > mean`), the Rust version of a Python `lambda`
- Counting words with a `HashMap`

## Run it

From the root of the repository:

```bash
cargo run -q -p lesson-06-collections-iterators
```

## What you should see

```text
mean = 80.33, standard deviation = 9.21
scores above the mean: [85.0, 90.0, 91.0]
the: 3
cat: 1
end: 1
```

[Back to all lessons](../README.md)
