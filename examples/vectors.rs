#[allow(clippy::useless_vec)]
fn main() {
    // ANCHOR: init
    let mut v1: Vec<i32> = Vec::new();  // optional type forcing
    let v2 = vec![1, 2, 3];  // type i32 inferred
    // ANCHOR_END: init

    // ANCHOR: update
    v1.push(1);
    let third: &i32 = &v2[2]; // can panic, use .get() instead
    v1.iter_mut().for_each(|e| *e += 1);
    let v3: Vec<i32> = v1.iter().map(|e| e + 1).collect();
    // ANCHOR_END: update
    // Did you notice something different between last 2 lines? In using `e`?
}
