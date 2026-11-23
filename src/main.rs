pub mod test;

#[tokio::main]
async fn main() {
    test::cube::make_cube().await;
}
