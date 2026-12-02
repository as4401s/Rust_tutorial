# Lesson 01: Hello, Cargo

Your first Rust program. Cargo is Rust's build tool and package manager: it compiles your code and runs it, much like `python` runs a script, with one extra step.

## What you will learn

- What a Rust project looks like: `Cargo.toml` (settings) and `src/main.rs` (code)
- Printing text with `println!` and filling in values with `{}` and `{name}`
- Why Rust is a compiled language: `cargo run` builds a program first, then starts it

## Run it

From the root of the repository:

```bash
cargo run -p lesson-01-hello-cargo
```

## What you should see

The first run prints the build lines, then the program's own output (the path in the first line is yours):

```text
   Compiling lesson-01-hello-cargo v0.1.0 (/path/to/Rust_tutorial/lesson-01-hello-cargo)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.16s
     Running `target/debug/lesson-01-hello-cargo`
Hello, Rust!
Welcome, learner number 1.
Rust is a compiled language.
```

Add `-q` for quiet mode (`cargo run -q -p lesson-01-hello-cargo`) to see only the program's output:

```text
Hello, Rust!
Welcome, learner number 1.
Rust is a compiled language.
```

[Back to all lessons](../README.md)
