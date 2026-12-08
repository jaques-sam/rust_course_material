// ANCHOR: slide
use cooptex::*;

// ANCHOR_END: slide
use std::thread;

fn main() {
    // ANCHOR: slide
    let (a, b) = (CoopMutex::new(0), CoopMutex::new(0));

    thread::scope(|s| {
        s.spawn(|| retry_loop(|| {
            let _a = a.lock()?.unwrap();
            let _b = b.lock()?.unwrap();  // `?`: drop locks & retry
            Ok(())
        }));
        s.spawn(|| retry_loop(|| {
            let _b = b.lock()?.unwrap();
            let _a = a.lock()?.unwrap();
            Ok(())
        }));
    });
    // ANCHOR_END: slide

    println!("no dead lock");
}
