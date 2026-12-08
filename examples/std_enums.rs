// Simplified definitions of the std enums, shadowing the ones of the prelude.

// ANCHOR: option
enum Option<T> {
    None,
    Some(T),
}
// ANCHOR_END: option

// ANCHOR: result
pub enum Result<T, E> {
    Ok(T),
    Err(E),
}
// ANCHOR_END: result

fn main() {
    let _present: Option<i32> = Option::Some(42);
    let _failed: Result<i32, String> = Result::Err("oops".to_string());
}
