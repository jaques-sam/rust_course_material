// Intentionally fails to compile, run with `--features compile-errors` to see the error.
// The fix: `cell.rs`.

fn main() {
    // ANCHOR: slide
    let mut x = 1;
    let y = &mut x;
    let z = &mut x; // error
    x = 2;
    *y = 3;
    *z = 4;
    println!("{}", x);
    // ANCHOR_END: slide
}
