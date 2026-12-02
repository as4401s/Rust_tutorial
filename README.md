# Rust_tutorial

Rust for AI: a hands-on tutorial for Python programmers. Seventeen small lessons, each one a program you can run, with a short header comment, commented steps and the output you should see. The code goes with the video tutorial from WhiskerBrief.

**Who it is for:** you know Python basics and Rust is new to you. Every idea is introduced before it is used, and the later lessons connect Rust to the things you already do in AI: matrix multiplication, gradient descent, a small neural network, tokens, parallel code, Python extensions and running a saved model.

## 1. Install Rust

Rust is installed with `rustup`, the official installer. It sets up `rustc` (the compiler), `cargo` (the build tool and package manager) and keeps them up to date.

### Mac

1. Open the Terminal app.
2. Install Apple's command line tools (they provide the C compiler and linker that Rust uses):
   ```bash
   xcode-select --install
   ```
3. Install Rust:
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```
   Press Enter to accept the default installation.
4. Close and reopen Terminal so the new commands are found.

### Windows

1. Download and run `rustup-init.exe` from <https://win.rustup.rs>.
2. When it asks for the Microsoft C++ Build Tools (MSVC), let it install them, or install "Visual Studio Build Tools" with the **Desktop development with C++** workload first.
3. Accept the default installation.
4. Open a new PowerShell or Command Prompt window.

### Linux, or Windows with WSL

Use the same `curl` command as on the Mac. You also need a C compiler (for example `sudo apt install build-essential` on Ubuntu).

### Check that it works

```bash
rustc --version
cargo --version
```

You should see a version number for each. To update later, run `rustup update`. To remove Rust, run `rustup self uninstall`.

**Versions.** The lessons were run with Rust 1.97.0. At the time of writing, the current stable release is 1.100.0 (12 November 2026, see the [Rust blog](https://blog.rust-lang.org/2026/11/12/Rust-1.100.0/)). The code uses the 2024 edition, which needs Rust 1.85 or newer, so any recent stable version runs it. Version numbers and the exact wording of compiler messages and timings on your screen will differ a little from the outputs shown here.

**Editor.** Visual Studio Code with the **rust-analyzer** extension gives you hints, error messages as you type and a Run button above `main`.

## 2. Get the code

```bash
git clone https://github.com/as4401s/Rust_tutorial.git
cd Rust_tutorial
```

## 3. Run a lesson

Lessons 01 to 14 and 17 belong to one Cargo workspace, so you run them from the root of the repository with the lesson's name:

```bash
cargo run -p lesson-01-hello-cargo
```

Add `-q` to hide the build messages, and `--release` for the fast, optimised build (it matters for the speed lessons). Lessons 15 and 16 have their own folders because they download larger libraries; their READMEs show the commands.

## The lessons

| # | Folder | What you learn |
|---|--------|----------------|
| 01 | [lesson-01-hello-cargo](lesson-01-hello-cargo) | Your first program, `cargo run`, printing |
| 02 | [lesson-02-variables-types](lesson-02-variables-types) | `let`, `mut`, types, shadowing, tuples, arrays |
| 03 | [lesson-03-control-flow](lesson-03-control-flow) | `if`, `for`, `while`, `loop` |
| 04 | [lesson-04-structs-methods](lesson-04-structs-methods) | `struct`, `impl`, a neuron with parameters |
| 05 | [lesson-05-enums-match](lesson-05-enums-match) | `enum`, `match`, `Option`, `Result` |
| 06 | [lesson-06-collections-iterators](lesson-06-collections-iterators) | `Vec`, `HashMap`, iterators, closures |
| 07 | [lesson-07-ownership](lesson-07-ownership) | Ownership, moves, borrowing, real compiler errors |
| 08 | [lesson-08-traits-generics](lesson-08-traits-generics) | Traits, generics, a model made of layers |
| 09 | [lesson-09-errors-tests](lesson-09-errors-tests) | Errors, `?`, `cargo test`, panics |
| 10 | [lesson-10-speed-dot-matmul](lesson-10-speed-dot-matmul) | Dot product, matrix multiplication, debug vs release vs Python vs NumPy |
| 11 | [lesson-11-linear-regression](lesson-11-linear-regression) | Loss, gradient, learning rate, gradient descent |
| 12 | [lesson-12-tiny-mlp](lesson-12-tiny-mlp) | A tiny neural network, shapes, parameter counts |
| 13 | [lesson-13-text-tokens](lesson-13-text-tokens) | Text to tokens and token IDs |
| 14 | [lesson-14-parallel-rayon](lesson-14-parallel-rayon) | All CPU cores with Rayon, safe threads |
| 15 | [lesson-15-candle-tensors](lesson-15-candle-tensors) | Tensors and layers with Candle |
| 16 | [lesson-16-python-extension](lesson-16-python-extension) | Rust functions you import from Python (PyO3, maturin) |
| 17 | [lesson-17-capstone-inference](lesson-17-capstone-inference) | Train in Python, run inference in Rust |

## Why Rust matters for AI work

Python stays the best place to explore ideas and train models. Rust is useful where speed, memory use and reliability matter:

- Many tools Python programmers use every day are written in Rust: for example uv, Ruff, Polars and the core of pydantic.
- The Hugging Face `tokenizers` library has its core in Rust, and Hugging Face's Candle and the Burn framework are machine learning frameworks written in Rust.
- With PyO3 and maturin you can write the slow part of a Python program in Rust and import it like any other module (lesson 16).
- Rust's ownership rules catch many memory and threading mistakes when the code is compiled (lessons 07 and 14).

In the [Stack Overflow Developer Survey 2025](https://survey.stackoverflow.co/2025/technology/), Rust was the most admired programming language.

## Python twins

Lessons 10 to 13 come with Python versions of the same programs, so you can compare the two languages line by line and check that both give the same numbers. Lesson 17 starts with a Python training script.

## Conventions in every lesson

- The top of each source file says what the program does, what it needs, how to run it and what to expect.
- Every `README.md` shows output from a real run.
- Programs that fail on purpose (in lessons 07, 09 and 14) are kept in separate files so the main programs always compile.
