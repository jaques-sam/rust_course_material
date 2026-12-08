// ANCHOR: slide
enum Message {
    Quit,  // first variant
    Move{x: i32, y: i32},  // struct
    Write(String),  // tuple struct
    ChangeColor(i32, i32, i32),  // tuple struct
}  // biggest variant size => Message size

impl Message {
    fn call(&self) {
        // tadaaa
    }
}

// ANCHOR_END: slide
fn main() {
    // ANCHOR: slide
    let m = Message::Write(String::from("hello"));
    m.call();
    // ANCHOR_END: slide
}
