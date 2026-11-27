use crate::window::window::start_loop;

pub mod window;

#[tokio::main]
async fn main() {
    start_loop().await;
}
