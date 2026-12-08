use std::cell::Cell;

fn main() {
    // ANCHOR: cell
    let x = Cell::new(1);
    let y = &x;
    let z = &x; // ok
    x.set(2);
    y.set(3);
    z.set(4);
    println!("{}", x.get());
    // ANCHOR_END: cell
}
