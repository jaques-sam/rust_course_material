struct Song;

async fn learn_song() -> Song { Song }
async fn sing_song(_song: Song) {}
async fn dance() {}

// ANCHOR: slide
async fn learn_and_sing() {
    let song = learn_song().await;
    sing_song(song).await;
}
async fn async_main() {
    let f1 = learn_and_sing();  // while blocked -> dance
    let f2 = dance();  // while blocked -> learn and sing
    futures::join!(f1, f2); // waits for multiple futures concurrently
    // If both futures are blocked, then `async_main` is blocked
}
// ANCHOR_END: slide

fn main() {
    futures::executor::block_on(async_main());
}
