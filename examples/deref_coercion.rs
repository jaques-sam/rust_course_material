fn hello(name: &str) {
    print!("Hello {}!", name);
}

fn main() {
    let name = Box::new(String::from("Sam"));
    hello(&name);  // &Box<String> -> &String -> &str

    hello(&(*name)[..]);  // without Deref coercion
}
