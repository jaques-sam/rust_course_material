use std::sync::Mutex;

fn main() {
    let data = Mutex::new(0);
    let _d1 = data.lock();
    let _d2 = data.lock(); // _d1 still held: blocks forever (or panics)

    println!("is not printed");
}
