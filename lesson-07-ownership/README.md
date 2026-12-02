# Lesson 07: Ownership, moves and borrowing

Ownership is the big idea of Rust. Every value has one owner; passing it on moves it; a reference lets someone borrow it. This is how Rust avoids a whole group of memory bugs without a garbage collector.

## What you will learn

- Scope, move, `clone`, `Copy`, shared borrows (`&`) and mutable borrows (`&mut`)
- How to read the compiler's error messages: they name the problem and often show the fix
- Four short programs in `compile_errors/` that fail on purpose

## Run it

From the root of the repository:

```bash
cargo run -q -p lesson-07-ownership
```

## What you should see

```text
inside the block: lives inside the braces
second_owner = tensor
original = weights, copy = weights
a = 5, b = 5
borrowed length = 8
still usable: gradient
consume() owns 'gradient'
consume() returned 8
after scaling: [10.0, 20.0, 30.0], mean = 20.0
```

## Programs that fail on purpose

Each file in `compile_errors/` breaks one rule. Compile it yourself (from inside `lesson-07-ownership/compile_errors`) and read the message.

### 1. Using a value after it moved: `rustc use_after_move.rs`
```text
error[E0382]: borrow of moved value: `first_owner`
 --> use_after_move.rs:7:16
  |
4 |     let first_owner = String::from("tensor");
  |         ----------- move occurs because `first_owner` has type `String`, which does not implement the `Copy` trait
5 |     let second_owner = first_owner;
  |                        ----------- value moved here
6 |     println!("{second_owner}");
7 |     println!("{first_owner}");
  |                ^^^^^^^^^^^ value borrowed here after move
  |
help: consider cloning the value if the performance cost is acceptable
  |
5 |     let second_owner = first_owner.clone();
  |                                   ++++++++

error: aborting due to 1 previous error

For more information about this error, try `rustc --explain E0382`.
```

### 2. Two writers at the same time: `rustc two_writers.rs`
```text
error[E0499]: cannot borrow `values` as mutable more than once at a time
 --> two_writers.rs:6:25
  |
5 |     let first_writer = &mut values;
  |                        ----------- first mutable borrow occurs here
6 |     let second_writer = &mut values;
  |                         ^^^^^^^^^^^ second mutable borrow occurs here
7 |     first_writer.push(4.0);
  |     ------------ first borrow later used here

error: aborting due to 1 previous error

For more information about this error, try `rustc --explain E0499`.
```

### 3. A reference that outlives its value: `rustc dangling_reference.rs`
```text
error[E0597]: `label` does not live long enough
 --> dangling_reference.rs:7:21
  |
6 |         let label = String::from("temporary");
  |             ----- binding `label` declared here
7 |         reference = &label;
  |                     ^^^^^^ borrowed value does not live long enough
8 |     } // `label` is cleaned up here, so `reference` would point at nothing
  |     - `label` dropped here while still borrowed
9 |     println!("{reference}");
  |                --------- borrow later used here

error: aborting due to 1 previous error

For more information about this error, try `rustc --explain E0597`.
```

### 4. Changing a variable that is not `mut`: `rustc change_immutable.rs`
```text
error[E0384]: cannot assign twice to immutable variable `learning_rate`
 --> change_immutable.rs:6:5
  |
4 |     let learning_rate = 0.1;
  |         ------------- first assignment to `learning_rate`
5 |     println!("{learning_rate}");
6 |     learning_rate = 0.2;
  |     ^^^^^^^^^^^^^^^^^^^ cannot assign twice to immutable variable
  |
help: consider making this binding mutable
  |
4 |     let mut learning_rate = 0.1;
  |         +++

error: aborting due to 1 previous error

For more information about this error, try `rustc --explain E0384`.
```

Wording of the messages can change a little between Rust versions. The error codes (E0382, E0499, E0597, E0384) stay the same, and `rustc --explain E0382` prints a longer explanation.

[Back to all lessons](../README.md)
