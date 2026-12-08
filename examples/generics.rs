// ANCHOR: struct
struct Any<T>(T);
// ANCHOR_END: struct

// ANCHOR: function
fn generic<T>(_s: Any<T>) {}
// ANCHOR_END: function

// ANCHOR: impl
impl<T> Any<T> {
    fn get(&self) -> &T {
        &self.0
    }
}
// ANCHOR_END: impl

fn main() {
    // ANCHOR: struct
    let _c: Any<char> = Any('c');
    // ANCHOR_END: struct
    println!("{}", _c.get());
    generic(_c);
}
