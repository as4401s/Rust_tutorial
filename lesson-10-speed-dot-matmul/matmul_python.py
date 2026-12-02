"""Lesson 10 (Python twin): the same 256 by 256 matrix multiplication, in plain Python and in NumPy.

What it does: builds the same two matrices as main.rs, multiplies them with three plain loops, and then with NumPy.
What it needs: Python 3. NumPy is optional (the NumPy line is skipped without it).
How to run:    python3 matmul_python.py
What to expect: the same checksum as the Rust program, and the time of each method in milliseconds.
"""
import time


def make_matrix(n, seed):
    """Row-after-row list of n*n numbers, identical to make_matrix in main.rs."""
    return [((i * seed) % 7) * 0.5 for i in range(n * n)]


def matmul(a, b, n):
    """Three plain loops, the same steps as the Rust function."""
    result = [0.0] * (n * n)
    for row in range(n):
        for col in range(n):
            total = 0.0
            for k in range(n):
                total += a[row * n + k] * b[k * n + col]
            result[row * n + col] = total
    return result


def main():
    n = 256
    a = make_matrix(n, 3)
    b = make_matrix(n, 5)

    start = time.perf_counter()
    c = matmul(a, b, n)
    plain_ms = (time.perf_counter() - start) * 1000
    print(f"plain Python  checksum: {sum(c)}  time: {plain_ms:.1f} ms")

    try:
        import numpy as np
    except ImportError:
        print("NumPy is not installed, skipping the NumPy line")
        return
    na = np.array(a, dtype=np.float32).reshape(n, n)
    nb = np.array(b, dtype=np.float32).reshape(n, n)
    start = time.perf_counter()
    nc = na @ nb
    numpy_ms = (time.perf_counter() - start) * 1000
    print(f"NumPy         checksum: {float(nc.astype(np.float64).sum())}  time: {numpy_ms:.1f} ms")


if __name__ == "__main__":
    main()
