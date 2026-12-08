// ANCHOR: slide
use std::collections::HashMap; // not in the prelude

// ANCHOR_END: slide
fn main() {
    // ANCHOR: slide
    let mut solar_distance = HashMap::from([
        ("Mercury", 0.4),
        ("Venus", 0.7),
        ("Earth", 1.0),
        ("Mars", 1.5),
    ]);
    solar_distance.insert("Mars", 1.5);
    let mercury = solar_distance.get(&"Mercury"); // Option<&f64>
    solar_distance.remove("Venus");
    // ANCHOR_END: slide

    println!("{solar_distance:?}");
}
