pub mod test;

#[tokio::main]
async fn main() {
    test::cube::make_cube_and_show_text_and_check_for_some_keypress_and_display_new_notation().await;
}
