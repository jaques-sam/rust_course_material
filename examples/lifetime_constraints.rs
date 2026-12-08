// Intentionally fails to compile, run with `--features compile-errors` to see the errors.

fn main() {
    // ANCHOR: plain
    {
        let x: &Vec<i32>;
        {
            let y = Vec::new();

            x = &y;

        }
        println!("x's length is {}", x.len());
    }

    // error: `y` does not live long enough
    // ANCHOR_END: plain

    // ANCHOR: annotated
    {
        let x: &Vec<i32>;
        {
            let y = Vec::new();  //--+
    //                               | y's lifetime
    //                               |
            x = &y;  //--------------|--------------+
    //                               |              |
        }  // <----------------------+              | x's lifetime
        println!("x's length is {}", x.len());//    |
    }  // <-----------------------------------------+

    // error: `y` does not live long enough
    // ANCHOR_END: annotated
}
