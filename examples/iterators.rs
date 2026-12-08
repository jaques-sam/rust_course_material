fn is_odd(x: &i32) -> bool {
    x % 2 != 0
}

fn main() {
    let v = [0, 1, 2, 3, 4];
    // ANCHOR: filter
    let v: Vec<_> = v.iter().filter(|&x| !is_odd(x)).collect();
    // ANCHOR_END: filter

    println!("{:?}", v);
}
