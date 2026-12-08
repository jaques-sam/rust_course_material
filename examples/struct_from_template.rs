#[derive(Debug)]
struct User {
    username: String,
    active: bool,
}

// ANCHOR: slide
impl User {
    fn create_from_template() -> User {
        User {
            username: "unknown".to_string(),
            active: true,
        }
    }
}

fn main() {
    let bk = User {
        username: String::from("BK"),
        ..User::create_from_template()
    };
    // ANCHOR_END: slide
    println!("{bk:?}");
    // ANCHOR: slide
}
// ANCHOR_END: slide
