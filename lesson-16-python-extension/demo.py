"""Lesson 16 (Python side): call the Rust functions and compare their speed with plain Python and NumPy.

What it does: imports the `rust_ai_tools` module built by maturin, checks each function against a plain Python
version, and times the Rust and Python versions on the same data.
What it needs: run `maturin develop --release` first (see src/lib.rs). NumPy is optional.
How to run:    python demo.py
What to expect: matching answers, a ValueError message for bad input, and a table of times in milliseconds.
"""
import math
import time

import rust_ai_tools as rust


def py_dot(a, b):
    return sum(x * y for x, y in zip(a, b))


def py_softmax(values):
    largest = max(values)
    exps = [math.exp(v - largest) for v in values]
    total = sum(exps)
    return [e / total for e in exps]


def py_edit_distance(a, b):
    previous = list(range(len(b) + 1))
    for i in range(1, len(a) + 1):
        current = [i] + [0] * len(b)
        for j in range(1, len(b) + 1):
            replace_cost = 0 if a[i - 1] == b[j - 1] else 1
            current[j] = min(previous[j] + 1, current[j - 1] + 1, previous[j - 1] + replace_cost)
        previous = current
    return previous[len(b)]


def timed(function, *args):
    start = time.perf_counter()
    result = function(*args)
    return result, (time.perf_counter() - start) * 1000


def main():
    # 1. The functions on small, easy numbers.
    print("dot([1, 2, 3], [4, 5, 6])           =", rust.dot([1, 2, 3], [4, 5, 6]))
    print("cosine_similarity([1, 0], [1, 1])    = %.4f" % rust.cosine_similarity([1, 0], [1, 1]))
    print("softmax([1, 2, 3])                   =", [round(p, 4) for p in rust.softmax([1, 2, 3])])
    print("edit_distance('kitten', 'sitting')   =", rust.edit_distance("kitten", "sitting"))

    # 2. A Rust error arrives in Python as a normal exception.
    try:
        rust.dot([1, 2], [1])
    except ValueError as error:
        print("ValueError from Rust:", error)

    # 3. Same answers as plain Python.
    a = [((i * 3) % 11) * 0.1 for i in range(1_000_000)]
    b = [((i * 5) % 13) * 0.1 for i in range(1_000_000)]
    text_a = "".join(chr(97 + (i * 7) % 26) for i in range(2000))
    text_b = "".join(chr(97 + (i * 11) % 26) for i in range(2000))

    rust_dot, rust_dot_ms = timed(rust.dot, a, b)
    py_dot_value, py_dot_ms = timed(py_dot, a, b)
    rust_edit, rust_edit_ms = timed(rust.edit_distance, text_a, text_b)
    py_edit, py_edit_ms = timed(py_edit_distance, text_a, text_b)
    assert abs(rust_dot - py_dot_value) < 1e-6 * abs(py_dot_value)
    assert rust_edit == py_edit
    assert all(abs(x - y) < 1e-12 for x, y in zip(rust.softmax([1, 2, 3]), py_softmax([1, 2, 3])))

    print("\nsame answers: dot = %.1f, edit_distance = %d" % (rust_dot, rust_edit))
    print("%-34s %12s %12s" % ("task", "plain Python", "Rust"))
    print("%-34s %9.1f ms %9.1f ms" % ("dot of two 1,000,000 lists", py_dot_ms, rust_dot_ms))
    print("%-34s %9.1f ms %9.1f ms" % ("edit distance of two 2,000 letters", py_edit_ms, rust_edit_ms))

    # 4. NumPy is the fair comparison for number crunching on arrays.
    try:
        import numpy as np
    except ImportError:
        return
    na, nb = np.array(a), np.array(b)
    _, numpy_ms = timed(np.dot, na, nb)
    print("NumPy np.dot on arrays: %.1f ms (the data is already an array, so there is nothing to convert)" % numpy_ms)


if __name__ == "__main__":
    main()
