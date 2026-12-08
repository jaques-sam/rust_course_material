// Intentionally fails to compile, run with `--features compile-errors` to see the error.
// The fix: `borrowing_reference.rs`.

// ANCHOR: slide
fn hold_my_vec<T>(_: Vec<T>) {
}

fn main() {
    let v = vec![1, 2, 3, 5, 7, 11, 13, 17];
    hold_my_vec(v);  // culprit
    let element = v.get(3);

    println!("Element '{:?}' taken from vector", element);
}
// ANCHOR_END: slide
