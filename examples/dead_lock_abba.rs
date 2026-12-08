use std::sync::Mutex;
use std::thread;

fn main() {
    // ANCHOR: slide
    let (a, b) = (Mutex::new(0), Mutex::new(0));

    thread::scope(|s| {
        s.spawn(|| { let _a = a.lock(); let _b = b.lock(); }); // a, then b
        s.spawn(|| { let _b = b.lock(); let _a = a.lock(); }); // b, then a
    });  // each waits for the other (timing dependent)
    // ANCHOR_END: slide

    println!("no dead lock this time");
}
