// ANCHOR: trait
trait Animal {
    fn noise(&self) -> String;

    fn has_tail(&self) -> bool {
        true
    }
}
// ANCHOR_END: trait

// ANCHOR: impl
struct Dog { name: String }

impl Animal for Dog {
    fn noise(&self) -> String { "woof!".to_string() }
    fn has_tail(&self) -> bool { true }
}

impl Dog {
    fn new(name: &str) -> Self {
        Dog { name: name.to_string() }
    }
    fn fetch(&self) { }
}
// ANCHOR_END: impl

fn main() {
    let dog = Dog::new("Fifi");
    println!("Dog {} does {}", dog.name, dog.noise());

    dog.fetch();
    assert!(dog.has_tail());
}
