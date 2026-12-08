// Intentionally fails to compile, run with `--features compile-errors` to see the error.
// The fix: `lifetime_annotations.rs`.

// ANCHOR: longest
fn longest(x: &str, y: &str) -> &str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}
// ANCHOR_END: longest

fn main() {
    println!("Longest is {}", longest("tiny", "large"));
}
