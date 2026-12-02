// Lesson 11: Training a model with gradient descent
//
// What it does: teaches a line y = w * x + b to fit ten data points. It first works one step by hand-sized numbers
// (the same numbers as the film and worked_examples.py), then runs 1000 training steps and prints the loss.
// What it needs: Rust (rustup). The Python twin (linear_regression.py) needs only Python 3.
// How to run:    cargo run -p lesson-11-linear-regression
// What to expect: the worked step, then the loss falling while w moves towards 2 and b towards 1.

/// Predictions of the line for every x.
fn predict(w: f64, b: f64, xs: &[f64]) -> Vec<f64> {
    xs.iter().map(|x| w * x + b).collect()
}

/// Loss: the average of the squared errors (prediction minus target).
fn loss(predictions: &[f64], targets: &[f64]) -> f64 {
    let n = predictions.len() as f64;
    predictions.iter().zip(targets).map(|(p, t)| (p - t).powi(2)).sum::<f64>() / n
}

/// Gradient: how much the loss changes when w or b change a little.
/// d_loss/d_w = 2 * average(error * x)     d_loss/d_b = 2 * average(error)
fn gradient(w: f64, b: f64, xs: &[f64], targets: &[f64]) -> (f64, f64) {
    let n = xs.len() as f64;
    let errors: Vec<f64> = predict(w, b, xs).iter().zip(targets).map(|(p, t)| p - t).collect();
    let dw = 2.0 * errors.iter().zip(xs).map(|(e, x)| e * x).sum::<f64>() / n;
    let db = 2.0 * errors.iter().sum::<f64>() / n;
    (dw, db)
}

fn main() {
    // ---- One step with three points (y = 2x + 1), the numbers used in the film ----
    let xs = [1.0, 2.0, 3.0];
    let targets = [3.0, 5.0, 7.0];
    let (mut w, mut b) = (0.0, 0.0);
    let learning_rate = 0.01;
    println!("start: w = {w}, b = {b}");
    println!("predictions = {:?}", predict(w, b, &xs));
    println!("loss = {:.4}", loss(&predict(w, b, &xs), &targets));
    let (dw, db) = gradient(w, b, &xs, &targets);
    println!("gradient: dw = {dw:.4}, db = {db:.4}");
    w -= learning_rate * dw;
    b -= learning_rate * db;
    println!("after one step with learning rate {learning_rate}: w = {w:.5}, b = {b:.5}");

    // ---- Full training on ten points with a little noise ----
    let xs: Vec<f64> = (0..10).map(|i| i as f64).collect();
    let noise = [0.3, -0.2, 0.1, -0.4, 0.2, 0.0, -0.1, 0.4, -0.3, 0.1];
    let targets: Vec<f64> = xs.iter().zip(noise).map(|(x, n)| 2.0 * x + 1.0 + n).collect();

    let (mut w, mut b) = (0.0, 0.0);
    println!();
    for epoch in 0..=1000 {
        if epoch % 200 == 0 {
            let l = loss(&predict(w, b, &xs), &targets);
            println!("epoch {epoch:3}  loss {l:9.4}  w {w:.4}  b {b:.4}");
        }
        let (dw, db) = gradient(w, b, &xs, &targets);
        w -= learning_rate * dw;
        b -= learning_rate * db;
    }
}
