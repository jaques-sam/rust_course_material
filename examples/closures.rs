#[rustfmt::skip]
fn main() {
    // ANCHOR: slide
    fn  add_one_fn   (x: u32) -> u32 { x + 1 }
    let add_one_v1 = |x: u32| -> u32 { x + 1 };
    let add_one_v2 = |x: u32|        { x + 1 };
    let add_one_v3 = |x: u32|          x + 1  ;
    // ANCHOR_END: slide
}
