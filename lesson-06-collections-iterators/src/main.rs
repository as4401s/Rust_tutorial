// Lesson 06: Collections, iterators and closures
//
// What it does: computes the mean and standard deviation of exam scores and counts words, the way a data pipeline would.
// What it needs: Rust (rustup).
// How to run:    cargo run -p lesson-06-collections-iterators
// What to expect: statistics for six scores, the scores above the mean, and word counts.

use std::collections::HashMap;

fn main() {
    // A `Vec` is a growable list, like a Python list that holds one type.
    let scores: Vec<f64> = vec![72.0, 85.0, 90.0, 66.0, 78.0, 91.0];

    // An iterator walks through the values one by one; `sum` adds them up.
    let total: f64 = scores.iter().sum();
    let mean = total / scores.len() as f64;

    // `map` applies a closure (a small unnamed function, like a Python lambda) to every value.
    let variance: f64 = scores.iter().map(|s| (s - mean).powi(2)).sum::<f64>() / scores.len() as f64;
    let std_dev = variance.sqrt();
    println!("mean = {mean:.2}, standard deviation = {std_dev:.2}");

    // `filter` keeps the values that pass a test and `collect` builds a new Vec, like a list comprehension.
    let above_mean: Vec<f64> = scores.iter().copied().filter(|s| *s > mean).collect();
    println!("scores above the mean: {above_mean:?}");

    // A `HashMap` stores key and value pairs, like a Python dict.
    let text = "the cat sat on the mat the end";
    let mut counts: HashMap<&str, i32> = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }

    // HashMap order is random, so we sort the pairs to get the same output every run.
    let mut pairs: Vec<(&str, i32)> = counts.into_iter().collect();
    pairs.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    for (word, count) in pairs.iter().take(3) {
        println!("{word}: {count}");
    }
}
