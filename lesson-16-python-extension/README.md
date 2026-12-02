# Lesson 16: Rust inside Python with PyO3 and maturin

You can write the slow part of a Python program in Rust and import it like any other module. PyO3 connects Rust to Python, and maturin builds and installs the module. This is how tools such as Polars and pydantic-core work.

## What you will learn

- Turning Rust functions into a Python module with `#[pyfunction]` and `#[pymodule]`
- Rust errors that arrive in Python as normal exceptions
- Where Rust helps most (loops over text, like edit distance) and where NumPy is already the right tool

## Run it

From the root of the repository:

```bash
cd lesson-16-python-extension
python3 -m venv .venv
source .venv/bin/activate          # Windows: .venv\Scripts\activate
pip install maturin numpy
maturin develop --release           # builds the Rust code and installs it into the virtual environment
python demo.py
```

## What you should see

```text
dot([1, 2, 3], [4, 5, 6])           = 32.0
cosine_similarity([1, 0], [1, 1])    = 0.7071
softmax([1, 2, 3])                   = [0.09, 0.2447, 0.6652]
edit_distance('kitten', 'sitting')   = 3
ValueError from Rust: lists must have the same length, got 2 and 1

same answers: dot = 299999.7, edit_distance = 1846
task                               plain Python         Rust
dot of two 1,000,000 lists              56.5 ms      35.1 ms
edit distance of two 2,000 letters     726.7 ms      13.8 ms
NumPy np.dot on arrays: 1.5 ms (the data is already an array, so there is nothing to convert)
```

Times differ from computer to computer. The pattern to look for: edit distance is dozens of times faster in Rust, the dot product of Python lists gains only a little because converting the lists takes time, and NumPy on arrays is fastest of all.

[Back to all lessons](../README.md)
