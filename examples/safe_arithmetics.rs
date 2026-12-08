// ANCHOR: square
// rust
fn square(num: i32) -> i32 {
    num * num
}
// ANCHOR_END: square

fn square_checked(num: i32) -> Option<i32> {
    num.checked_mul(num)
}

fn square_i64(num: i32) -> i64 {
    i64::from(num) * i64::from(num)
}

fn main() {
    println!("Square with overflow check: {:?}", square_checked(46341));
    println!("Square simply using i64: {:?}", square_i64(46341));
    println!("Square without check: {:?}", square(46341)); // debug build: panics
}
