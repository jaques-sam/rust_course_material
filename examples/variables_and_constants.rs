// Intentionally fails to compile, run with `--features compile-errors` to see the errors.

// ANCHOR: c
// ANCHOR: cpp
// Globals: declared outside all scopes
static LANGUAGE: &str = "Rust"; // in binary & `'static` memory
const THRESHOLD: i32 = 10; // not in binary -> copied in place

fn main() {
    const N: i32 = 16i32; // optional type suffix

    println!("This is {LANGUAGE}");
    println!("The threshold is {THRESHOLD}");
    let saturated = N > THRESHOLD;

    THRESHOLD = 5;  // Error! Cannot modify a `const`
    // ANCHOR_END: cpp
    LANGUAGE = "C"; // Error!
    // ANCHOR_END: c
    // ANCHOR: cpp
    LANGUAGE = "C++"; // Error!
    // ANCHOR: c
}
// ANCHOR_END: c
// ANCHOR_END: cpp
