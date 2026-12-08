struct Streamers();

impl Streamers {
    async fn start(&self, id: &str) -> Result<(), String> {
        // logic which starts a particular streamer
        Err(format!("cannot find {id}"))
    }
}

fn main() {}

// Run with `cargo test --example tokio_test`
#[cfg(test)]
mod tests {
    use super::*;

    // ANCHOR: test
    #[tokio::test]
    async fn starting_streamer_that_does_not_exist_should_fail() {
        let manager = Streamers();

        assert!(manager.start("id").await.is_err());
    }
    // ANCHOR_END: test
}
