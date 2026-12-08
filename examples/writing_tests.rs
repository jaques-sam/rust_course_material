fn add(a: u32, b: u32) -> u32 {
    a.checked_add(b).expect("overflow")
}

fn main() {
    println!("2 + 2 = {}", add(2, 2));
}

// Run with `cargo test --example writing_tests`
// ANCHOR: tests
#[cfg(test)] // only compiled for `cargo test`
mod tests {
    use super::*;

    #[test]
    fn it_adds() { assert_eq!(add(2, 2), 4); }

    #[test]
    #[should_panic(expected = "overflow")]
    fn it_panics() { add(u32::MAX, 1); }
}
// ANCHOR_END: tests
