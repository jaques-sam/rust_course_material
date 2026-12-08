fn main() {}

// Run with `cargo test --example mockall`
#[cfg(test)]
mod test {
    use mockall::automock;

    // ANCHOR: slide
    #[automock]
    trait MyTrait {
        fn foo(&self) -> u32;
        fn bar(&self, x: u32, y: u32) -> u32;
    }

    // ANCHOR_END: slide
    #[test]
    fn test_mockall() {
        // ANCHOR: slide
        let mut mock = MockMyTrait::new();
        mock.expect_foo()
            .return_const(42u32);
        mock.expect_bar()
            .returning(|x, y| x + y);
        // ANCHOR_END: slide

        assert_eq!(mock.foo(), 42);
        assert_eq!(mock.bar(1, 2), 3);
    }
}
