// ANCHOR: slide
#[macro_export]
macro_rules! vec {
    ( $( $x:expr ),* ) => {
        {
            let mut temp_vec = Vec::new();
            $(
                temp_vec.push($x);
            )*
            temp_vec
        }
    };
}
// ANCHOR_END: slide

fn main() {
    let v: Vec<u32> = vec![1, 2, 3]; // uses the macro above, not `std::vec!`
    println!("{v:?}");
}
