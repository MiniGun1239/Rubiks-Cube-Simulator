use crate::app::window::start_loop;

pub mod app;

#[tokio::main]
async fn main() {
    start_loop().await;
}
