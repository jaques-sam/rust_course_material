#[allow(clippy::single_match)] // the `match` is the long form of `if let`
fn main() {
    let number = Some(7);

    // ANCHOR: match
    match number {
      Some(i) => println!("number is: {i}"),
      _ => {},
    };
    // ANCHOR_END: match

    // ANCHOR: if_let
    if let Some(i) = number {  // i = number.1 ; shorter match
      println!("number is: {i}");
    } else {
      println!("no number");
    }
    // ANCHOR_END: if_let
}
