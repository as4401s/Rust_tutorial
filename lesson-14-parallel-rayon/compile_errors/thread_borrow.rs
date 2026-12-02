// Compile error: a new thread borrows a list that might be gone before the thread finishes.
// Try it with:  rustc thread_borrow.rs
use std::thread;

fn main() {
    let weights = vec![0.1, 0.2, 0.3];
    let worker = thread::spawn(|| {
        println!("weights: {:?}", weights);
    });
    worker.join().unwrap();
}
