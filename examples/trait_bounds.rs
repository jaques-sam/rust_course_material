use std::fmt::{Debug, Display};

// ANCHOR: display
fn printer<T: Display>(t: T) { // == fn printer(t: impl Display)
    println!("{}", t);  // "{}" for Display
}
// ANCHOR_END: display

// ANCHOR: debug
#[derive(Debug)]
struct Rectangle { length: f64, height: f64 }

fn print_debug<T: Debug>(t: &T) {
    println!("{:?}", t);  // "{:?}" for Debug
}
// ANCHOR_END: debug

trait TraitB {}
trait TraitC {}
trait TraitE {}
trait TraitF {}
trait MyTrait<A, D> {}

mod inline_bounds {
    use super::*;

    struct YourType;

    // ANCHOR: multiple
    impl <A: TraitB + TraitC, D: TraitE + TraitF> MyTrait<A, D> for YourType {}

    // More expressive `where` clause
    // ANCHOR_END: multiple
}

mod where_clause {
    use super::*;

    struct YourType;

    // ANCHOR: multiple
    impl <A, D> MyTrait<A, D> for YourType
    where
        A: TraitB + TraitC,
        D: TraitE + TraitF {}
    // ANCHOR_END: multiple
}

fn main() {
    printer(42);
    print_debug(&Rectangle { length: 2.0, height: 1.5 });
}
