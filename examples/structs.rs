struct User {  // Definition
    username: String,
    active: bool,
}

impl User {  // Implementation
    fn isActive(&self) -> bool { self.active }
}

struct ColorRGB(i32, i32, i32);  // Tuple struct
struct UnitStruct;

fn main() {
    let sj = User {  // Instantiation
        username: String::from("SJ"),
        active: true,
    };
    let black = ColorRGB(0, 0, 0);
    println!("Black is 3x {}", black.0);
    let isActive = sj.isActive();
}
