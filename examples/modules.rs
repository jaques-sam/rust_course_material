// ANCHOR: slide
mod house { // extract to file with rust-mod-generator
    pub mod kitchen {
        pub fn turn_on_light() {}
    }
}

pub fn turn_on_all_lights() {
    crate::house::kitchen::turn_on_light();
}
// ANCHOR_END: slide

mod garage {
    pub mod sensors {
        pub fn door_open() -> bool { true } // output of a sensor
    }
    pub use sensors::door_open; // re-export: `garage::door_open()`
}

fn main() {
    turn_on_all_lights();
    crate::turn_on_all_lights(); // same as previous

    let _ = garage::door_open();
}
