use crate::window::window::start_loop;

pub mod window;

#[tokio::main]
async fn main() {
    window::cube::make_cube_and_show_text_and_check_for_some_keypress_and_display_new_notation().await;

    if false {
        start_loop().await;
    }
}
