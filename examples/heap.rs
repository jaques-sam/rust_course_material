fn main() {
    let result = heap();
}

fn heap() -> Box<u32> {
    let b = Box::new(88);
    b
}
