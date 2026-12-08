// ANCHOR: deref
use std::ops::Deref;

// ANCHOR_END: deref
// ANCHOR: my_box
// Own smart pointer
struct MyBox<T>(T);

impl<T> MyBox<T> {
    fn new(x: T) -> MyBox<T> {
        MyBox(x)
    }
}
// ANCHOR_END: my_box

// ANCHOR: deref
impl<T> Deref for MyBox<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.0
    }
}

fn main() {
    let x = 5;
    let y = MyBox::new(x);
    assert_eq!(5, *y);
}
// ANCHOR_END: deref
