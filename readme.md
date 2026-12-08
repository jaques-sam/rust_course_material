# Rust Course Material

## The slides

Download them here in [Releases](https://github.com/jaques-sam/rust_course_material/releases).


## All code samples

Make sure you have rust installed:
```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Run an example ./examples/mutability.rs:
```sh
cargo run --example mutability
```

To verify all example code:

```sh
cd rust_course_material
cargo clippy --workspace --all-targets --tests --examples -- -D warnings
```

Some examples intentionally fail to compile, to show the compiler error
(e.g. `borrowing`, `variables_and_constants`, see `required-features` in `Cargo.toml`).
They only build with the `compile-errors` feature:

```sh
cargo run --example borrowing --features compile-errors
```

Run the tests of the examples:

```sh
cargo test --examples
```

### Code on the slides

The slides of the Rust presentation (`slides/build.py`) include their Rust code
from these examples. A slide shows the whole file, or only the lines between anchor comments:

```rust
fn main() {
    // ANCHOR: init
    let v = vec![1, 2, 3];  // only this line is shown, dedented
    // ANCHOR_END: init
}
```

An anchor can be opened and closed several times: its parts are joined, each part dedented on its own.
That hides a `main()` wrapper or helper code that the slide doesn't need.
Keep the anchor names when editing an example, the slides refer to them.


## Exercises

Install rustlings:

```sh
cargo install rustlings
```

Create the repo & enter:
```sh
rustlings init
cd rustlings/
```

Make a snapshot before solving exercises:
```sh
git add .
git commit -m "init"
```

You're set!
Start the exercises:
```sh
rustlings
```

Open each file from the instruction & solve them one by one!!

If you want to run individual tests:
```sh
rustlings hint if1  # optional hint
rustlings run if1
```
