fn is_even(x: i32) -> bool {
    x % 2 == 0 // no semi-colon, no return
}

#[allow(clippy::never_loop)] // the inner loop of `loop_label` never loops
fn main() {
    // if-else statement
    let condition = true;
    // ANCHOR: if_else
    let number = if condition { 5 } else { 6 };
    // ANCHOR_END: if_else

    println!("{}", number);

    // if-let statement => shorter match w/ 1 branch
    let num = Some(4);
    if let Some(i) = num {
        // creates a var i = num.1 in case num is 'Some'
        println!("number is: {}", i);
    }

    // ranged for loops
    // ANCHOR: for_loop
    for number in (1..4).rev() {
        println!("{}!", number);
    }
    // ANCHOR_END: for_loop

    let mut even = Vec::<_>::new();
    for i in (1..4).rev() {
        if is_even(i) {
            even.push(i);
        }
    }
    println!("{:?}", even);

    // loop labels: break out of the outer loop from the inner one
    // ANCHOR: loop_label
    let magic = 'a: loop { loop { break 'a 42; } };
    // ANCHOR_END: loop_label
    println!("{magic}");
}
