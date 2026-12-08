// ANCHOR: first_word
fn first_word(s: &String) -> &str {
    let bytes = s.as_bytes();
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }

    &s[..]
}
// ANCHOR_END: first_word

fn main() {
    // ANCHOR: slices
    let s = "Hello world".to_owned(); // or .to_string()
    let hello: &str = &s[0..5];
    let world: &str = &s[6..11];
    // ANCHOR_END: slices

    println!("{hello}, {world}, {}", first_word(&s));
}
