struct SemVer(u32, u32, u32);

#[allow(unreachable_patterns)]
fn main() {
    // ANCHOR: option
    let optional = Some(0);

    match optional {
        Some(i) => println!("{i}"),
        None => println!("No value.")
    }
    // ANCHOR_END: option

    let number = -1;
    // ANCHOR: number
    match number {
        1 => println!("one"),
        2 | 3 => println!("two or three"),
        4..=9 => println!("within range"),
        x if x > 10 => println!("more than ten: {x}"),
        x => println!("{x}"),  // OR next line
        _ => println!("default Case")  // -> exhaustive
    }
    // ANCHOR_END: number

    // ANCHOR: tuple_struct
    let version = SemVer(1, 32, 2);
    match version {
        SemVer(major, _, _) => {
            println!("{major}");
        }
    }
    // ANCHOR_END: tuple_struct
}
