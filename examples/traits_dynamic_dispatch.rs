trait Animal {
    fn noise(&self) -> &str { "" } // default impl
}

struct Dog {
    name: &'static str,
}

impl Animal for Dog {
    fn noise(&self) -> &str {
        "woof!"
    }
}

impl Dog {  // equal to new<T: Dog>
    fn new(name: &'static str) -> Dog {
        Dog { name }
    }
}

// ANCHOR: zoo
struct Zoo {
    animals: Vec<Box<dyn Animal>>, // fat pointer
}

impl Zoo {
    fn make_some_noise(&self) {
        for animal in self.animals.iter() {
            println!("{}", animal.noise());
        }
    }
}
// ANCHOR_END: zoo

fn main() {
    let zoo = Zoo {
        animals: vec![Box::new(Dog::new("Fifi"))],
    };

    zoo.make_some_noise();
}
