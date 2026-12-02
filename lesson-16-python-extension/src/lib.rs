// Lesson 16: Rust inside Python with PyO3 and maturin
//
// What it does: turns four small Rust functions into a Python module called `rust_ai_tools`:
// dot, cosine_similarity, softmax and edit_distance. Python calls them like any other function.
// What it needs: Rust (rustup), Python 3.9 or newer and maturin (`pip install maturin`).
// How to run:    python3 -m venv .venv && source .venv/bin/activate      (Windows: .venv\Scripts\activate)
//                pip install maturin
//                maturin develop --release        (builds the Rust code and installs it into the venv)
//                python demo.py
// What to expect: the four functions working, a clear error for bad input, and a timing comparison.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

/// Dot product of two lists of numbers.
#[pyfunction]
fn dot(a: Vec<f64>, b: Vec<f64>) -> PyResult<f64> {
    if a.len() != b.len() {
        // A Rust error becomes a normal Python exception (a ValueError here).
        return Err(PyValueError::new_err(format!(
            "lists must have the same length, got {} and {}",
            a.len(),
            b.len()
        )));
    }
    Ok(a.iter().zip(&b).map(|(x, y)| x * y).sum())
}

/// Cosine similarity: 1 means the lists point the same way, 0 means unrelated, -1 means opposite.
#[pyfunction]
fn cosine_similarity(a: Vec<f64>, b: Vec<f64>) -> PyResult<f64> {
    let top = dot(a.clone(), b.clone())?;
    let length_a = a.iter().map(|x| x * x).sum::<f64>().sqrt();
    let length_b = b.iter().map(|x| x * x).sum::<f64>().sqrt();
    if length_a == 0.0 || length_b == 0.0 {
        return Err(PyValueError::new_err("a list of only zeros has no direction"));
    }
    Ok(top / (length_a * length_b))
}

/// Softmax: turns any list of scores into probabilities that add up to 1.
#[pyfunction]
fn softmax(values: Vec<f64>) -> Vec<f64> {
    // Subtracting the largest value first keeps exp() from overflowing and gives the same answer.
    let largest = values.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let exps: Vec<f64> = values.iter().map(|v| (v - largest).exp()).collect();
    let total: f64 = exps.iter().sum();
    exps.iter().map(|e| e / total).collect()
}

/// Edit distance: the fewest single-letter changes (insert, delete, replace) that turn one text into the other.
#[pyfunction]
fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    // Only two rows of the table are needed at any time.
    let mut previous: Vec<usize> = (0..=b.len()).collect();
    let mut current = vec![0; b.len() + 1];
    for i in 1..=a.len() {
        current[0] = i;
        for j in 1..=b.len() {
            let replace_cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            current[j] = (previous[j] + 1) // delete
                .min(current[j - 1] + 1) // insert
                .min(previous[j - 1] + replace_cost); // replace (or keep)
        }
        std::mem::swap(&mut previous, &mut current);
    }
    previous[b.len()]
}

/// The module Python imports: `import rust_ai_tools`.
#[pymodule]
fn rust_ai_tools(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(dot, module)?)?;
    module.add_function(wrap_pyfunction!(cosine_similarity, module)?)?;
    module.add_function(wrap_pyfunction!(softmax, module)?)?;
    module.add_function(wrap_pyfunction!(edit_distance, module)?)?;
    Ok(())
}
